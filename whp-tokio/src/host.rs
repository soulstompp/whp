// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later

//! One request on the tokio stack: each wait the request hands back is an await, so its thread
//! runs other requests meanwhile, and the page's bytes so far go out at every wait.

use std::io::Write;

use whp::{Outcome, Page, Refusal, Request, Step, Store, Wait};

use crate::store::FileStore;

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

/// Runs `page`, as the working directory names it, to its end, writing it to `sink`: the store's
/// root is the working directory, the request's too. Loading the page itself is one of its waits.
pub async fn page(
    store: &'static FileStore,
    page: &str,
    sink: &mut (dyn Write + Send),
) -> Result<Served, Refused> {
    let cwd = store.root().as_os_str().as_encoded_bytes().to_vec();
    let (entry, waited) = match store.kept(page.as_bytes(), &cwd, &cwd) {
        Some(p) => (p, 0),
        None => {
            let p = load(store, page.as_bytes().to_vec(), cwd.clone(), cwd)
                .await
                .map_err(|refusal| Refused { refusal, waits: 1 })?;
            (p, 1)
        }
    };
    match run(store, entry, sink, false).await {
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

/// Runs `entry` to its end, writing it to `sink`; `served` tells it `whp serve` serves it, where its
/// working directory is its own directory, as PHP's server has it, and otherwise the store's root.
pub async fn run(
    store: &'static FileStore,
    entry: &'static Page,
    sink: &mut (dyn Write + Send),
    served: bool,
) -> Result<Served, Refused> {
    let mut waits = 0;
    let refused = |refusal: Refusal, waits: u64| Refused { refusal, waits };
    let mut request = Request::new(store, entry);
    if served {
        request.served();
    } else {
        request.in_dir(store.root().as_os_str().as_encoded_bytes());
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
                }
            }
        }
    }
}
