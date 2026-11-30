// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! The round's counters, read around each request: the polls the stack gave its task, the waits
//! it made and how often it resumed on another thread; the files the store read and the bytes the
//! process read; the bytes the request's blocks held, and the process's block bytes and resident
//! memory once it had gone; and when it started and ended. A request's own tasks are the ones the
//! host spawned for its plugins' waits: the round waits on those, and never on a task the stack
//! or a plugin keeps on purpose, such as a pool's.

use std::fmt::Write as _;
use std::future::Future;
use std::io::Write;
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::thread::ThreadId;
use std::time::Instant;

use crate::Args;
use crate::host;
use crate::store::FileStore;

/// What the round reads of one request besides its row: its own tasks still pending, and the
/// bytes its blocks held once it had gone.
#[derive(Default)]
struct Own {
    pending: AtomicU64,
    left: AtomicU64,
}

impl Own {
    fn pending(&self) -> u64 {
        self.pending.load(Ordering::Relaxed)
    }

    fn left(&self) -> u64 {
        self.left.load(Ordering::Relaxed)
    }
}

tokio::task_local! {
    /// The request whose task is running.
    static OWN: Arc<Own>;
}

/// One of a request's own tasks: pending until this goes with the task's future.
pub struct OwnTask(Option<Arc<Own>>);

impl Drop for OwnTask {
    fn drop(&mut self) {
        if let Some(own) = &self.0 {
            own.pending.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// A task about to be spawned for the running request, counted as its own until it goes.
pub fn own_task() -> OwnTask {
    OwnTask(
        OWN.try_with(|own| {
            own.pending.fetch_add(1, Ordering::Relaxed);
            own.clone()
        })
        .ok(),
    )
}

/// The running request has gone: what its blocks still hold.
pub fn request_gone(held: &whp::HeldBytes) {
    let _ = OWN.try_with(|own| own.left.store(held.get() as u64, Ordering::Relaxed));
}

/// A future that counts how often the stack polls it, and how often a poll finds it on a thread
/// other than the one it last ran on.
struct Counted<F> {
    inner: Pin<Box<F>>,
    polls: Arc<AtomicU32>,
    moves: Arc<AtomicU32>,
    last: Option<ThreadId>,
}

impl<F: Future> Future for Counted<F> {
    type Output = F::Output;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        self.polls.fetch_add(1, Ordering::Relaxed);
        let here = std::thread::current().id();
        if self.last.is_some_and(|t| t != here) {
            self.moves.fetch_add(1, Ordering::Relaxed);
        }
        self.last = Some(here);
        self.inner.as_mut().poll(cx)
    }
}

/// One request's row of the round.
#[derive(Debug, Default, Clone)]
pub struct Row {
    pub request: u64,
    pub batch: u64,
    pub polls: u32,
    pub moves: u32,
    pub waits: u64,
    pub page_reads: u64,
    pub page_bytes: u64,
    pub rchar: i64,
    pub peak_bytes: u64,
    pub block_bytes: u64,
    pub out_bytes: u64,
    pub calls: u64,
    pub call_block_max: u64,
    pub live_blocks_after: i64,
    /// The cells the request left, read as its blocks went: 0 where every holder was counted.
    pub live_cells_after: i64,
    /// The most cells the request held live at once.
    pub cells_most: u64,
    /// How long the request's cell table grew.
    pub cell_table: u64,
    pub rss_kb_after: i64,
    pub hwm_kb_after: i64,
    pub threads: i64,
    pub workers: u64,
    pub teardown_waits: u64,
    /// The request's own tasks still pending once it had gone: 0 for a request that ended well.
    pub own_tasks_after: u64,
    /// The tasks the stack held as the request ended, other than the request's own: those the
    /// host keeps, such as a pool's. -1 for a request among others, whose tasks it would count.
    pub host_tasks: i64,
    pub started_us: u64,
    pub ended_us: u64,
    pub refused: bool,
}

/// The process's `rchar`, and the bytes reading it took.
fn rchar() -> (i64, i64) {
    let text = std::fs::read_to_string("/proc/self/io").unwrap_or_default();
    let n = text
        .lines()
        .find_map(|l| l.strip_prefix("rchar: "))
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(-1);
    (n, text.len() as i64)
}

/// The process's threads (the stack's workers and the blocking threads it keeps, which it lets go
/// once they have idled long enough), its resident memory and the most it has held, in kB.
fn status() -> (i64, i64, i64) {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| -> i64 {
        text.lines()
            .find_map(|l| l.strip_prefix(name))
            .and_then(|v| v.trim().trim_end_matches("kB").trim().parse().ok())
            .unwrap_or(-1)
    };
    (field("Threads:"), field("VmRSS:"), field("VmHWM:"))
}

/// One request on its own task, its row read around it. A request run alone writes to stdout and
/// reads the process's bytes; one among others keeps its page to compare, and cannot read the
/// process's bytes, which the others read at the same time.
async fn request(
    store: &'static FileStore,
    given: &'static host::Given,
    n: u64,
    batch: u64,
    alone: bool,
    t0: Instant,
) -> (Result<(Vec<u8>, u8), whp::Refusal>, Row, Arc<Own>) {
    let polls = Arc::new(AtomicU32::new(0));
    let moves = Arc::new(AtomicU32::new(0));
    let own = Arc::new(Own::default());
    let mine = own.clone();
    let task = Counted {
        inner: Box::pin(OWN.scope(own.clone(), async move {
            let started = t0.elapsed().as_micros() as u64;
            let (reads0, bytes0) = store.reads();
            let (rchar0, read_len) = if alone { rchar() } else { (0, 0) };
            let mut kept_out = Vec::new();
            let result = if alone {
                let mut out = std::io::BufWriter::new(std::io::stdout());
                host::page(store, given, &mut out).await
            } else {
                host::page(store, given, &mut kept_out).await
            };
            // The tasks the stack holds as the request ends: this one, its own still pending, and
            // the host's.
            let stack = tokio::runtime::Handle::current()
                .metrics()
                .num_alive_tasks() as u64;
            let pending = mine.pending();
            let (rchar1, _) = if alone { rchar() } else { (0, 0) };
            let (reads1, bytes1) = store.reads();
            // The request's blocks have gone: their cells were read as they went. A request among
            // others reads what every request that ended meanwhile did.
            let cells = whp::take_ended_cells();
            let row = Row {
                request: n,
                batch,
                waits: match &result {
                    Ok(s) => s.waits,
                    Err(r) => r.waits,
                },
                page_reads: reads1 - reads0,
                page_bytes: bytes1 - bytes0,
                rchar: if alone {
                    rchar1 - rchar0 - read_len
                } else {
                    -1
                },
                peak_bytes: result.as_ref().map_or(0, |s| s.outcome.peak_bytes as u64),
                block_bytes: result.as_ref().map_or(0, |s| s.outcome.block_bytes as u64),
                out_bytes: result.as_ref().map_or(0, |s| s.outcome.out_bytes),
                calls: result.as_ref().map_or(0, |s| s.outcome.calls),
                call_block_max: result
                    .as_ref()
                    .map_or(0, |s| s.outcome.call_block_max as u64),
                refused: result.is_err(),
                started_us: started,
                ended_us: t0.elapsed().as_micros() as u64,
                live_blocks_after: -1,
                live_cells_after: cells.left as i64,
                cells_most: cells.most as u64,
                cell_table: cells.table as u64,
                rss_kb_after: -1,
                hwm_kb_after: -1,
                own_tasks_after: pending,
                host_tasks: if alone {
                    stack.saturating_sub(1 + pending) as i64
                } else {
                    -1
                },
                ..Row::default()
            };
            (
                result
                    .map(|s| (kept_out, s.outcome.status))
                    .map_err(|r| r.refusal),
                row,
            )
        })),
        polls: polls.clone(),
        moves: moves.clone(),
        last: None,
    };
    let (result, mut row) = tokio::spawn(task).await.expect("the request's task");
    row.polls = polls.load(Ordering::Relaxed);
    row.moves = moves.load(Ordering::Relaxed);
    (result, row, own)
}

/// Reads the process once the stack has let the request's tasks go, its own and the request's
/// own task: it finishes letting a task go after its handle has the output. The tasks the host
/// keeps it never waits on.
async fn settle(row: &mut Row, own: &Own) {
    let m = tokio::runtime::Handle::current().metrics();
    let mut waits = 0u64;
    let kept = row.host_tasks.max(0) as usize;
    while own.pending() > 0 || m.num_alive_tasks() > kept {
        waits += 1;
        tokio::task::yield_now().await;
    }
    let (threads, rss, hwm) = status();
    row.threads = threads;
    row.rss_kb_after = rss;
    row.hwm_kb_after = hwm;
    row.live_blocks_after = whp::live_block_bytes() as i64;
    row.workers = m.num_workers() as u64;
    row.teardown_waits = waits;
}

/// Runs the requests the arguments ask for, and writes their round.
pub async fn drive(
    store: &'static FileStore,
    given: &'static host::Given,
    args: &Args,
) -> Result<u8, whp::Refusal> {
    let t0 = Instant::now();
    // Every row is written before the first request, so filling them moves no memory.
    let mut rows = vec![Row::default(); (args.repeat + args.concurrent) as usize];
    let mut filled = 0;
    let mut failed = None;
    let mut status = 0;
    for n in 0..args.repeat {
        let (result, mut row, own) = request(store, given, n, 0, true, t0).await;
        settle(&mut row, &own).await;
        rows[filled] = row;
        filled += 1;
        match result {
            Ok((_, s)) => status = s,
            Err(r) => {
                failed = Some(r);
                break;
            }
        }
    }
    if args.concurrent > 0 && failed.is_none() {
        let handles: Vec<_> = (0..args.concurrent)
            .map(|n| tokio::spawn(request(store, given, n, 1, false, t0)))
            .collect();
        let mut first: Option<Vec<u8>> = None;
        for h in handles {
            let (result, row, _) = h.await.expect("the batch's task");
            rows[filled] = row;
            filled += 1;
            match result {
                Ok((bytes, _)) => match &first {
                    None => first = Some(bytes),
                    Some(f) if *f != bytes => {
                        failed = Some(whp::Refusal::at(
                            "two requests at once gave different pages",
                            0,
                        ));
                    }
                    Some(_) => {}
                },
                Err(r) => failed = Some(r),
            }
        }
        if let Some(bytes) = first {
            let _ = std::io::stdout().write_all(&bytes);
        }
    }
    if let Some(file) = &args.round {
        write(file, &rows[..filled])
            .map_err(|e| whp::Refusal::at(format!("writing the round: {e}"), 0))?;
    }
    match failed {
        Some(r) => Err(r),
        None => Ok(status),
    }
}

/// The round of a server: each request's row, appended to its file as the request ends.
pub struct Log {
    file: Mutex<std::fs::File>,
    t0: Instant,
    next: AtomicU64,
}

impl Log {
    pub fn create(path: &str) -> std::io::Result<&'static Log> {
        let file = std::fs::File::create(path)?;
        Ok(Box::leak(Box::new(Log {
            file: Mutex::new(file),
            t0: Instant::now(),
            next: AtomicU64::new(0),
        })))
    }
}

/// Runs a served request on a task of its own, counted as a request of `whp run` is, and appends
/// its row to `log` when it ends. Over HTTP a row holds what its request did: its polls, moves
/// and waits, its page, its calls and its blocks' bytes at the peak, and once it has gone, the
/// bytes its blocks still hold and its own tasks still pending; what the process read, the
/// request cannot tell apart from what the server read.
pub fn spawn_served<F>(request: F, log: &'static Log)
where
    F: Future<Output = Result<host::Served, host::Refused>> + Send + 'static,
{
    let polls = Arc::new(AtomicU32::new(0));
    let moves = Arc::new(AtomicU32::new(0));
    let n = log.next.fetch_add(1, Ordering::Relaxed);
    let t0 = log.t0;
    let own = Arc::new(Own::default());
    let mine = own.clone();
    let task = Counted {
        inner: Box::pin(OWN.scope(own, async move {
            let begun = t0.elapsed().as_micros() as u64;
            let result = request.await;
            Row {
                live_blocks_after: mine.left() as i64,
                own_tasks_after: mine.pending(),
                request: n,
                waits: match &result {
                    Ok(s) => s.waits,
                    Err(r) => r.waits,
                },
                peak_bytes: result.as_ref().map_or(0, |s| s.outcome.peak_bytes as u64),
                block_bytes: result.as_ref().map_or(0, |s| s.outcome.block_bytes as u64),
                out_bytes: result.as_ref().map_or(0, |s| s.outcome.out_bytes),
                calls: result.as_ref().map_or(0, |s| s.outcome.calls),
                refused: result.is_err(),
                started_us: begun,
                ended_us: t0.elapsed().as_micros() as u64,
                ..Row::default()
            }
        })),
        polls: polls.clone(),
        moves: moves.clone(),
        last: None,
    };
    tokio::spawn(async move {
        let mut row = task.await;
        row.polls = polls.load(Ordering::Relaxed);
        row.moves = moves.load(Ordering::Relaxed);
        let line = format!(
            "{{\"request\":{},\"polls\":{},\"moves\":{},\"waits\":{},\"peak_bytes\":{},\"block_bytes\":{},\"out_bytes\":{},\"calls\":{},\"live_blocks_after\":{},\"own_tasks_after\":{},\"started_us\":{},\"ended_us\":{},\"refused\":{}}}\n",
            row.request,
            row.polls,
            row.moves,
            row.waits,
            row.peak_bytes,
            row.block_bytes,
            row.out_bytes,
            row.calls,
            row.live_blocks_after,
            row.own_tasks_after,
            row.started_us,
            row.ended_us,
            row.refused
        );
        let mut file = log.file.lock().expect("the round's file");
        if let Err(e) = file.write_all(line.as_bytes()) {
            eprintln!("whp: writing the round: {e}");
        }
    });
}

/// The round as JSON lines.
fn write(file: &str, rows: &[Row]) -> std::io::Result<()> {
    let mut s = String::new();
    for r in rows {
        let _ = writeln!(
            s,
            "{{\"request\":{},\"batch\":{},\"polls\":{},\"moves\":{},\"waits\":{},\"page_reads\":{},\"page_bytes\":{},\"rchar\":{},\"peak_bytes\":{},\"block_bytes\":{},\"out_bytes\":{},\"calls\":{},\"call_block_max\":{},\"live_blocks_after\":{},\"live_cells_after\":{},\"cells_most\":{},\"cell_table\":{},\"rss_kb_after\":{},\"hwm_kb_after\":{},\"threads\":{},\"workers\":{},\"teardown_waits\":{},\"own_tasks_after\":{},\"host_tasks\":{},\"started_us\":{},\"ended_us\":{},\"refused\":{}}}",
            r.request,
            r.batch,
            r.polls,
            r.moves,
            r.waits,
            r.page_reads,
            r.page_bytes,
            r.rchar,
            r.peak_bytes,
            r.block_bytes,
            r.out_bytes,
            r.calls,
            r.call_block_max,
            r.live_blocks_after,
            r.live_cells_after,
            r.cells_most,
            r.cell_table,
            r.rss_kb_after,
            r.hwm_kb_after,
            r.threads,
            r.workers,
            r.teardown_waits,
            r.own_tasks_after,
            r.host_tasks,
            r.started_us,
            r.ended_us,
            r.refused
        );
    }
    std::fs::write(file, s)
}
