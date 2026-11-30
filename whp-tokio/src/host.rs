// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! One request on the tokio stack: each wait the request hands back is an await, so its thread
//! runs other requests meanwhile, and the page's bytes so far go out at every wait. A plugin's
//! wait is its future, awaited inside the request's task on the stack's own runtime, and dropped
//! with the request if the request goes first.

use std::io::Write;

use std::time::{SystemTime, UNIX_EPOCH};

use whp::plugin::Host;
use whp::{CommandLine, HttpRequest, Outcome, Page, Refusal, Request, Step, Store, Wait};

use crate::store::FileStore;

/// What `whp run`'s command line gives each request of its page: the page's path and the
/// arguments after it as written, the environment as the process received it, and the plugins
/// compiled in.
pub struct Given {
    pub path: Vec<u8>,
    pub args: Vec<Vec<u8>>,
    pub env: Vec<(Vec<u8>, Vec<u8>)>,
    pub plugins: &'static Host,
}

impl Given {
    /// What fills one request, which begins now.
    fn command_line(&self) -> CommandLine {
        CommandLine {
            path: self.path.clone(),
            args: self.args.clone(),
            env: self.env.clone(),
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default(),
        }
    }
}

/// A request run to its end, and how many times it waited.
#[cfg_attr(not(feature = "round"), allow(dead_code))]
pub struct Served {
    pub outcome: Outcome,
    pub waits: u64,
}

/// Loads a page on the stack's blocking threads, where waiting on the disk holds up no request.
pub async fn load(
    store: &'static FileStore,
    path: Vec<u8>,
    from_dir: Vec<u8>,
    cwd: Vec<u8>,
) -> Result<&'static Page, Refusal> {
    tokio::task::spawn_blocking(move || store.load(&path, &from_dir, &cwd))
        .await
        .map_err(|e| Refusal::at(format!("loading a page: {e}"), 0))?
}

fn flush(sink: &mut (dyn Write + Send)) -> Result<(), Refusal> {
    sink.flush()
        .map_err(|e| Refusal::at(format!("writing the page out: {e}"), 0))
}

/// A request whp refused, and how many times it waited before it was.
#[derive(Debug)]
pub struct Refused {
    pub refusal: Refusal,
    pub waits: u64,
}

/// Runs the page `given` names, as the working directory names it, to its end, writing it to
/// `sink`: the store's root is the working directory, the request's too, and the request is
/// filled as PHP's command line fills it. Loading the page itself is one of its waits.
pub async fn page(
    store: &'static FileStore,
    given: &Given,
    sink: &mut (dyn Write + Send),
) -> Result<Served, Refused> {
    let filled = given.command_line();
    let cwd = store.root().as_os_str().as_encoded_bytes().to_vec();
    let (entry, waited) = match store.kept(&given.path, &cwd, &cwd) {
        Some(p) => (p, 0),
        None => {
            let p = load(store, given.path.clone(), cwd.clone(), cwd)
                .await
                .map_err(|refusal| Refused { refusal, waits: 1 })?;
            (p, 1)
        }
    };
    match run(store, given.plugins, entry, sink, Fill::CommandLine(filled)).await {
        Ok(mut served) => {
            served.waits += waited;
            Ok(served)
        }
        Err(mut r) => {
            r.waits += waited;
            Err(r)
        }
    }
}

/// What fills a request: the command line, or the HTTP request `whp serve` read.
pub enum Fill {
    CommandLine(CommandLine),
    Http(Box<HttpRequest>),
}

/// Runs `entry` to its end, writing it to `sink`: filled as the command line gives it, its
/// working directory the store's root; or served by `whp serve`, filled from the HTTP request,
/// its working directory its own directory, as PHP's server has it. The request has the
/// plugins compiled in.
pub async fn run(
    store: &'static FileStore,
    plugins: &'static Host,
    entry: &'static Page,
    sink: &mut (dyn Write + Send),
    filled: Fill,
) -> Result<Served, Refused> {
    let mut waits = 0;
    let refused = |refusal: Refusal, waits: u64| Refused { refusal, waits };
    let mut request = Request::new(store, entry);
    request.plugins(plugins);
    match filled {
        Fill::CommandLine(given) => {
            request.command_line(given);
            request.in_dir(store.root().as_os_str().as_encoded_bytes());
        }
        Fill::Http(given) => request.http(*given),
    }
    loop {
        let step = request.resume(sink).map_err(|r| refused(r, waits))?;
        match step {
            Step::Done(outcome) => {
                flush(sink).map_err(|r| refused(r, waits))?;
                return Ok(Served { outcome, waits });
            }
            Step::Wait(wait) => {
                flush(sink).map_err(|r| refused(r, waits))?;
                waits += 1;
                match wait {
                    Wait::Sleep(d) => tokio::time::sleep(d).await,
                    Wait::Page {
                        path,
                        from_dir,
                        cwd,
                    } => {
                        let page = load(store, path, from_dir, cwd)
                            .await
                            .map_err(|r| refused(request.failed(r), waits))?;
                        request.loaded(page);
                    }
                    Wait::Later(later) => request.answered(later.await),
                }
            }
        }
    }
}
