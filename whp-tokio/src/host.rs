// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! One request on the tokio stack: each wait the request hands back is an await, so its thread
//! runs other requests meanwhile, and the page's bytes so far go out at every wait. A plugin's
//! wait is its future, run on a task of the stack's own while the request awaits only its
//! answer, so whatever the future steps through wakes the request once, when the answer is in;
//! the task is ended with the request if the request goes first.

use std::io::Write;

use std::time::{SystemTime, UNIX_EPOCH};

use whp::ini::Process;
use whp::plugin::{Data, Host, Later, Stop};
use whp::{CommandLine, HttpRequest, Outcome, Page, Refusal, Request, Step, Store, Wait};

use crate::store::FileStore;

/// What `whp run`'s command line gives each request of its page: the page's path and the
/// arguments after it as written, the environment as the process received it, the plugins
/// compiled in, and the settings the process's files and flags gave it.
pub struct Given {
    pub path: Vec<u8>,
    pub args: Vec<Vec<u8>>,
    pub env: Vec<(Vec<u8>, Vec<u8>)>,
    pub plugins: &'static Host,
    pub settings: &'static Process,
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

/// Appends `bytes` to the file at `path`, made with `mode` where there is none, on the stack's
/// blocking threads: a log's line, or what `error_log()` writes to a file.
async fn append(path: Vec<u8>, bytes: Vec<u8>, mode: u32) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::OpenOptionsExt;
    tokio::task::spawn_blocking(move || {
        let path = std::path::PathBuf::from(std::ffi::OsString::from_vec(path));
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .mode(mode)
            .open(path)?;
        file.write_all(&bytes)
    })
    .await
    .unwrap_or_else(|e| Err(std::io::Error::other(e)))
}

/// Loads a page on the stack's blocking threads, where waiting on the disk holds up no request:
/// a page a request runs first as named, and one it includes found along its `include_path`.
pub async fn load(
    store: &'static FileStore,
    path: Vec<u8>,
    from_dir: Vec<u8>,
    cwd: Vec<u8>,
    include_path: Option<Vec<u8>>,
) -> Result<&'static Page, Refusal> {
    tokio::task::spawn_blocking(move || match include_path {
        None => store.load(&path, &from_dir, &cwd),
        Some(ip) => store.load_on(&path, &from_dir, &cwd, &ip),
    })
    .await
    .map_err(|e| Refusal::at(format!("loading a page: {e}"), 0))?
}

/// A plugin's wait on its own task, which is ended when the request awaiting it goes first.
struct Away(tokio::task::JoinHandle<Result<Data, Stop>>);

impl Drop for Away {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// A plugin's wait, run on a task of the stack's own: its answer, or its panic carried on into
/// the request's task.
async fn away(later: Later) -> Result<Data, Stop> {
    // The task is the request's own: the round waits on it and charges it to the request, and
    // never what the plugin itself spawns from inside it.
    #[cfg(feature = "round")]
    let later = {
        let mine = crate::round::own_task();
        async move {
            let _mine = mine;
            later.await
        }
    };
    let mut task = Away(tokio::spawn(later));
    match (&mut task.0).await {
        Ok(answer) => answer,
        Err(e) => match e.try_into_panic() {
            Ok(panic) => std::panic::resume_unwind(panic),
            Err(e) => {
                Err(Refusal::at(format!("a plugin's wait ended before its answer: {e}"), 0).into())
            }
        },
    }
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
            let p = load(store, given.path.clone(), cwd.clone(), cwd, None)
                .await
                .map_err(|refusal| Refused { refusal, waits: 1 })?;
            (p, 1)
        }
    };
    let host = (given.plugins, given.settings);
    match run(store, host, entry, sink, Fill::CommandLine(filled)).await {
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

/// What fills a request: the command line, or the HTTP request `whp serve` read, with where to
/// send the response's head once the request has sent it.
pub enum Fill {
    CommandLine(CommandLine),
    Http(Box<HttpRequest>, tokio::sync::oneshot::Sender<Head>),
}

/// A response's head, as PHP's server sends it: whether it answers `500 Internal Server Error`,
/// and its `Content-type`, none where it sends no such header.
pub struct Head {
    pub server_error: bool,
    pub content_type: Option<Vec<u8>>,
}

/// Runs `entry` to its end, writing it to `sink`: filled as the command line gives it, its
/// working directory the store's root; or served by `whp serve`, filled from the HTTP request,
/// its working directory its own directory, as PHP's server has it. The request has the
/// plugins compiled in, and starts from the process's settings.
pub async fn run(
    store: &'static FileStore,
    (plugins, settings): (&'static Host, &'static Process),
    entry: &'static Page,
    sink: &mut (dyn Write + Send),
    filled: Fill,
) -> Result<Served, Refused> {
    let mut request = Request::new(store, entry);
    #[cfg(feature = "round")]
    let held = request.held_bytes();
    let result = go(&mut request, store, (plugins, settings), sink, filled).await;
    // The request goes, and with it everything it made; the round reads what is left of it.
    drop(request);
    #[cfg(feature = "round")]
    crate::round::request_gone(&held);
    result
}

/// Fills `request` and runs it to its end, each wait an await.
async fn go(
    request: &mut Request<'static, FileStore>,
    store: &'static FileStore,
    (plugins, settings): (&'static Host, &'static Process),
    sink: &mut (dyn Write + Send),
    filled: Fill,
) -> Result<Served, Refused> {
    let mut waits = 0;
    let refused = |refusal: Refusal, waits: u64| Refused { refusal, waits };
    request.plugins(plugins);
    request.settings(settings);
    let mut head = None;
    match filled {
        Fill::CommandLine(given) => {
            request.command_line(given);
            request.in_dir(store.root().as_os_str().as_encoded_bytes());
        }
        Fill::Http(given, to) => {
            request.http(*given);
            head = Some(to);
        }
    }
    loop {
        let step = request.resume(sink).map_err(|r| refused(r, waits))?;
        // What the page wrote to stderr goes to the process's, as PHP's process writes it.
        let errors = request.stderr();
        if !errors.is_empty() {
            let _ = std::io::stderr().write_all(&errors);
        }
        // The head goes once the request has sent it, before any of the page.
        if let Some(content_type) = request.head()
            && let Some(to) = head.take()
        {
            let server_error = matches!(&step, Step::Done(o) if o.server_error);
            let content_type = content_type.map(<[u8]>::to_vec);
            let _ = to.send(Head {
                server_error,
                content_type,
            });
        }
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
                        include_path,
                    } => {
                        let page = load(store, path, from_dir, cwd, Some(include_path))
                            .await
                            .map_err(|r| refused(request.failed(r), waits))?;
                        request.loaded(page);
                    }
                    Wait::Later(later) => request.answered(away(later).await),
                    Wait::Append { path, bytes, mode } => {
                        request.appended(append(path, bytes, mode).await)
                    }
                }
            }
        }
    }
}
