// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `whp serve <dir>`: the pages under a directory, over HTTP/1.1. One HTTP request is one
//! request, on a task of its own. Its page goes out as it is written, a frame at every wait, as
//! PHP's own server sends a page. Its path finds its page as PHP's server finds it, and its
//! request line and headers, read as they were sent, and the form its body holds, read before the
//! page, fill the request's superglobals.

use std::collections::hash_map::RandomState;
use std::convert::Infallible;
use std::ffi::OsStr;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Write};
use std::net::SocketAddr;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use hyper::body::{Body as _, Bytes, Frame, Incoming};
use hyper::header::CONTENT_TYPE;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode, Version};
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use whp::{BodyForm, Form, HttpRequest, Limits, Page, Refusal, Store};

use crate::host;
use crate::store::FileStore;

/// What a page is sent as: PHP's default type and charset.
const HTML: &str = "text/html; charset=UTF-8";

/// What serves the page, as `$_SERVER['SERVER_SOFTWARE']` says.
const SOFTWARE: &str = concat!("whp/", env!("CARGO_PKG_VERSION"));

/// The methods PHP's server runs a page for; it answers any other with 501, and so does a client
/// whose method is written in another case. `CONNECT` is not among them: hyper takes a request
/// with it for a tunnel.
const METHODS: &[&str] = &[
    "GET",
    "HEAD",
    "POST",
    "PUT",
    "DELETE",
    "OPTIONS",
    "PATCH",
    "TRACE",
    "PROPFIND",
    "PROPPATCH",
    "MKCOL",
    "COPY",
    "MOVE",
    "LOCK",
    "UNLOCK",
    "SEARCH",
    "REPORT",
    "MKCALENDAR",
    "MKACTIVITY",
    "CHECKOUT",
    "MERGE",
    "M-SEARCH",
    "NOTIFY",
    "SUBSCRIBE",
    "UNSUBSCRIBE",
];

/// A response's body: the frames its request sends, in order. It ends when the request ends, and
/// breaks where the request was refused.
pub struct Body {
    frames: UnboundedReceiver<Result<Bytes, Refusal>>,
    /// A page's body breaks only after its head has gone out, as the head went before the page
    /// ran: the break that comes first is held back one poll, while the head is written.
    head_first: bool,
    held: Option<Refusal>,
}

impl Body {
    fn empty() -> Self {
        let (_, frames) = unbounded_channel();
        Body::of(frames, false)
    }

    /// A body that breaks before its first byte.
    fn broken(r: Refusal) -> Self {
        let (to, frames) = unbounded_channel();
        let _ = to.send(Err(r));
        Body::of(frames, false)
    }

    fn of(frames: UnboundedReceiver<Result<Bytes, Refusal>>, head_first: bool) -> Self {
        Body {
            frames,
            head_first,
            held: None,
        }
    }
}

impl hyper::body::Body for Body {
    type Data = Bytes;
    type Error = Refusal;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Refusal>>> {
        if let Some(r) = self.held.take() {
            return Poll::Ready(Some(Err(r)));
        }
        let frame = self.frames.poll_recv(cx);
        if std::mem::take(&mut self.head_first)
            && let Poll::Ready(Some(Err(r))) = frame
        {
            self.held = Some(r);
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        frame.map(|frame| frame.map(|r| r.map(Frame::data)))
    }
}

/// Where a request writes its page: what it wrote before a wait, and PHP's output buffer let go
/// of, is one frame, sent at the wait. Sending never makes the request wait. A body its request
/// did not end is broken, so a client never takes the page so far for the whole page. Answering
/// `HEAD`, the page is run whole and none of it is sent.
struct Frames {
    pending: Vec<u8>,
    /// What PHP's output buffer holds, under `output_buffering`.
    held: Vec<u8>,
    /// The size of PHP's output buffer: none (0), one of no size that holds the whole page (1),
    /// or one let go of each time it holds this many bytes.
    buffer: i64,
    to: UnboundedSender<Result<Bytes, Refusal>>,
    ended: bool,
    unsent: bool,
}

impl Frames {
    fn new(to: UnboundedSender<Result<Bytes, Refusal>>, unsent: bool, buffer: i64) -> Self {
        Frames {
            pending: Vec::new(),
            held: Vec::new(),
            buffer,
            to,
            ended: false,
            unsent,
        }
    }

    /// The request ended and its page goes out whole, what PHP's output buffer held with it.
    fn end(&mut self) {
        self.pending.append(&mut self.held);
        let _ = self.flush();
        self.ended = true;
    }

    /// Breaks the body.
    fn refuse(&mut self, r: Refusal) {
        let _ = self.to.send(Err(r));
        self.ended = true;
    }
}

impl Drop for Frames {
    /// A request that stopped without ending, as a panicking one does, breaks its body.
    fn drop(&mut self) {
        if !self.ended {
            self.refuse(Refusal::at("the request stopped before its page ended", 0));
        }
    }
}

impl Write for Frames {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.unsent {
            return Ok(bytes.len());
        }
        match self.buffer {
            ..=0 => self.pending.extend_from_slice(bytes),
            1 => self.held.extend_from_slice(bytes),
            n => {
                self.held.extend_from_slice(bytes);
                if self.held.len() as i64 >= n {
                    self.pending.append(&mut self.held);
                }
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let frame = Bytes::from(std::mem::take(&mut self.pending));
        self.to
            .send(Ok(frame))
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "the client has gone"))
    }
}

/// What a server serves, where it listens, the environment it was started with, and where it
/// writes its round.
#[derive(Clone, Copy)]
pub struct Server {
    pub store: &'static FileStore,
    /// The plugins compiled in, which every request has.
    pub plugins: &'static whp::plugin::Host,
    /// The settings the server's files and flags gave it, which every request starts from.
    pub settings: &'static whp::ini::Process,
    pub addr: SocketAddr,
    pub env: &'static [(Vec<u8>, Vec<u8>)],
    #[cfg(feature = "round")]
    pub log: Option<&'static crate::round::Log>,
}

/// A connection's stream, keeping every byte read off it until a request's head is taken: hyper
/// reads a head for its own use, and `$_SERVER` is filled from the head as it was sent.
struct Recorded {
    stream: TcpStream,
    seen: Arc<Mutex<Vec<u8>>>,
}

impl AsyncRead for Recorded {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let before = buf.filled().len();
        let r = Pin::new(&mut this.stream).poll_read(cx, buf);
        if let Poll::Ready(Ok(())) = r {
            this.seen
                .lock()
                .expect("a connection's bytes")
                .extend_from_slice(&buf.filled()[before..]);
        }
        r
    }
}

impl AsyncWrite for Recorded {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().stream).poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_shutdown(cx)
    }

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().stream).poll_write_vectored(cx, bufs)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }
}

/// A request's head as it was sent: its target and each header line's name and value, the
/// value's leading spaces dropped, as PHP's server reads them.
#[derive(Debug, PartialEq, Eq)]
struct Head {
    target: Vec<u8>,
    headers: Vec<(Vec<u8>, Vec<u8>)>,
}

/// Takes the next request's head off a connection's bytes: the empty lines before it skipped, up
/// to the empty line that ends it.
fn take_head(seen: &mut Vec<u8>) -> Option<Head> {
    let mut start = 0;
    while seen[start..].starts_with(b"\r\n") || seen[start..].starts_with(b"\n") {
        start += if seen[start] == b'\r' { 2 } else { 1 };
    }
    let mut lines = Vec::new();
    let mut at = start;
    let end = loop {
        let nl = at + seen[at..].iter().position(|&b| b == b'\n')?;
        let line = &seen[at..nl];
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            break nl + 1;
        }
        lines.push(line.to_vec());
        at = nl + 1;
    };
    seen.drain(..end);
    let mut lines = lines.into_iter();
    let request_line = lines.next()?;
    let target = request_line.split(|&b| b == b' ').nth(1)?.to_vec();
    let headers = lines
        .map(|l| {
            let colon = l.iter().position(|&b| b == b':').unwrap_or(l.len());
            let value = l.get(colon + 1..).unwrap_or_default();
            let value = &value[value.iter().position(|&b| b != b' ').unwrap_or(value.len())..];
            (l[..colon].to_vec(), value.to_vec())
        })
        .collect();
    Some(Head { target, headers })
}

/// The path and the query of a request's target, as PHP's server splits it: a fragment cut off,
/// the path up to the first `?`, the `?`s that begin the query dropped, and an absolute target's
/// scheme and host passed over.
fn split_target(target: &[u8]) -> (&[u8], &[u8]) {
    let target = &target[..target
        .iter()
        .position(|&b| b == b'#')
        .unwrap_or(target.len())];
    let (path, query) = match target.iter().position(|&b| b == b'?') {
        Some(q) => (&target[..q], &target[q + 1..]),
        None => (target, &b""[..]),
    };
    let query = &query[query.iter().position(|&b| b != b'?').unwrap_or(query.len())..];
    let path = match path.windows(3).position(|w| w == b"://") {
        Some(s) if !path.starts_with(b"/") => {
            let rest = &path[s + 3..];
            rest.iter()
                .position(|&b| b == b'/')
                .map_or(&b"/"[..], |p| &rest[p..])
        }
        _ => path,
    };
    (path, query)
}

/// A path decoded and set straight as PHP's server reads it to find its page: `%XX` decoded,
/// repeated `/` one, `.` dropped and `..` taking the segment before it off, never past the
/// served directory. Its segments, and whether it ends at a directory (a `/`, `.` or `..` last).
/// None where it holds a NUL or does not begin with `/`.
fn path_segments(path: &[u8]) -> Option<(Vec<Vec<u8>>, bool)> {
    if !path.starts_with(b"/") {
        return None;
    }
    let hex = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    let mut decoded = Vec::with_capacity(path.len());
    let mut i = 0;
    while i < path.len() {
        if path[i] == b'%'
            && i + 2 < path.len()
            && let (Some(h), Some(l)) = (hex(path[i + 1]), hex(path[i + 2]))
        {
            decoded.push(h << 4 | l);
            i += 3;
            continue;
        }
        decoded.push(path[i]);
        i += 1;
    }
    if decoded.contains(&0) {
        return None;
    }
    let mut segments: Vec<Vec<u8>> = Vec::new();
    let mut trailing = false;
    for s in decoded[1..].split(|&b| b == b'/') {
        trailing = matches!(s, b"" | b"." | b"..");
        match s {
            b"" | b"." => {}
            b".." => {
                segments.pop();
            }
            s => segments.push(s.to_vec()),
        }
    }
    Some((segments, trailing))
}

/// The page a request's path names, as PHP's server finds it: its file under the served
/// directory, its `SCRIPT_NAME`, and its `PATH_INFO`.
#[derive(Debug, PartialEq, Eq)]
struct Found {
    file: Vec<u8>,
    script_name: Vec<u8>,
    path_info: Option<Vec<u8>>,
}

/// Joins segments with `/`.
fn joined(segments: &[Vec<u8>]) -> Vec<u8> {
    segments.join(&b'/')
}

/// The page `segments` name under `root`, as PHP's server finds it: the longest leading part of
/// the path that is there, a `.php` file, with the rest of the path its `PATH_INFO`; or a
/// directory the path names whole, with its `index.php`. None where the path names something else
/// there: another file, which PHP's server sends as it is, or nothing, where it looks for an
/// index in the directories above; whp serve answers neither yet.
fn find(root: &Path, segments: &[Vec<u8>], trailing: bool) -> Option<Found> {
    for i in (0..=segments.len()).rev() {
        let rel = joined(&segments[..i]);
        let Ok(meta) = std::fs::metadata(root.join(OsStr::from_bytes(&rel))) else {
            continue;
        };
        if meta.is_file() {
            let php = rel.len() >= 4 && rel[rel.len() - 4..].eq_ignore_ascii_case(b".php");
            if !php {
                return None;
            }
            let path_info = (i < segments.len() || trailing).then(|| {
                let mut info = b"/".to_vec();
                info.extend(joined(&segments[i..]));
                if trailing && i < segments.len() {
                    info.push(b'/');
                }
                info
            });
            let mut script_name = b"/".to_vec();
            script_name.extend_from_slice(&rel);
            return Some(Found {
                file: rel,
                script_name,
                path_info,
            });
        }
        if !meta.is_dir() || i < segments.len() {
            return None;
        }
        let mut file = rel;
        if !file.is_empty() {
            file.push(b'/');
        }
        file.extend_from_slice(b"index.php");
        if !root.join(OsStr::from_bytes(&file)).is_file() {
            return None;
        }
        let mut script_name = b"/".to_vec();
        script_name.extend_from_slice(&file);
        return Some(Found {
            file,
            script_name,
            path_info: None,
        });
    }
    None
}

/// The page a request's path names, and its file loaded: a page the store keeps by the path's
/// whole name is found with no look at the directory.
async fn entry(
    store: &'static FileStore,
    segments: Vec<Vec<u8>>,
    trailing: bool,
) -> Result<Option<(Found, &'static Page)>, Refusal> {
    let root = store.root().as_os_str().as_bytes();
    if !segments.is_empty() && !trailing {
        let name = joined(&segments);
        if let Some(page) = store.kept(&name, root, root) {
            let mut script_name = b"/".to_vec();
            script_name.extend_from_slice(&name);
            let found = Found {
                file: name,
                script_name,
                path_info: None,
            };
            return Ok(Some((found, page)));
        }
    }
    let dir = root.to_vec();
    tokio::task::spawn_blocking(move || {
        let Some(found) = find(store.root(), &segments, trailing) else {
            return Ok(None);
        };
        let page = store.load(&found.file, &dir, &dir)?;
        Ok(Some((found, page)))
    })
    .await
    .map_err(|e| Refusal::at(format!("loading a page: {e}"), 0))?
}

fn status(code: StatusCode) -> Response<Body> {
    let mut r = Response::new(Body::empty());
    *r.status_mut() = code;
    r
}

/// A request refused before its page: said on stderr, its body broken. A method PHP's server
/// does not take is answered 501, as PHP's server answers it, so that hyper never takes a refused
/// `CONNECT` for a tunnel opened.
fn refused(r: Refusal, method: &Method) -> Response<Body> {
    eprintln!("{r}");
    let mut response = Response::new(Body::broken(r));
    if !METHODS.contains(&method.as_str()) {
        *response.status_mut() = StatusCode::NOT_IMPLEMENTED;
    }
    response
        .headers_mut()
        .insert(CONTENT_TYPE, hyper::header::HeaderValue::from_static(HTML));
    response
}

/// Why `whp serve` refuses a request before finding its page, if it does: a head it did not find
/// as sent, or reads otherwise than hyper; a method PHP's server does not run a page for; a body
/// sent in chunks, which it does not read.
fn refusal(req: &Request<Incoming>, head: Option<&Head>) -> Option<Refusal> {
    let target = head.map_or_else(|| req.uri().to_string().into_bytes(), |h| h.target.clone());
    let at = |what: String| Some(Refusal::at(what, 0).in_file(&target));
    let Some(head) = head else {
        return at("a request whose head whp serve did not find as it was sent".into());
    };
    if head.headers.len() != req.headers().len() {
        return at("a request head whp serve reads otherwise than hyper reads it".into());
    }
    if req.method() == Method::CONNECT {
        return at("the request method CONNECT, which hyper takes for a tunnel".into());
    }
    if !METHODS.contains(&req.method().as_str()) {
        return at(format!(
            "the request method {}, which PHP's server does not run a page for",
            req.method()
        ));
    }
    if !req.body().is_end_stream() && req.body().size_hint().exact().is_none() {
        return at("a request body sent in chunks, which whp serve does not read".into());
    }
    None
}

/// What an upload whose temporary file could not be made is refused as: PHP warns about it.
const NO_TEMP_FILE: &str = "an upload whose temporary file whp serve could not make";

/// Where PHP's server writes its uploads with no `upload_tmp_dir`: the system's temporary
/// directory, `TMPDIR` where the server's environment sets it, its trailing `/` dropped, and
/// `/tmp` where it does not.
fn temp_dir(env: &[(Vec<u8>, Vec<u8>)]) -> PathBuf {
    let set = env
        .iter()
        .rev()
        .find(|(k, _)| k == b"TMPDIR")
        .map(|(_, v)| v.as_slice())
        .filter(|v| !v.is_empty());
    let Some(dir) = set else {
        return PathBuf::from("/tmp");
    };
    let mut end = dir.len();
    while end > 1 && dir[end - 1] == b'/' {
        end -= 1;
    }
    PathBuf::from(OsStr::from_bytes(&dir[..end]))
}

/// A name for an upload's temporary file as PHP names one: `php`, thirteen characters of
/// `0`-`9` and `a`-`v`, then six letters and digits.
fn temp_name() -> Vec<u8> {
    static MADE: AtomicU64 = AtomicU64::new(0);
    const FIRST: &[u8; 32] = b"0123456789abcdefghijklmnopqrstuv";
    const LAST: &[u8; 62] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut h = RandomState::new().build_hasher();
    h.write_u64(MADE.fetch_add(1, Ordering::Relaxed));
    h.write_u128(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
    );
    let mut a = h.finish();
    h.write_u8(0);
    let mut b = h.finish();
    let mut name = b"php".to_vec();
    for _ in 0..12 {
        name.push(FIRST[(a & 31) as usize]);
        a >>= 5;
    }
    name.push(FIRST[(b & 31) as usize]);
    b >>= 5;
    for _ in 0..6 {
        name.push(LAST[(b % 62) as usize]);
        b /= 62;
    }
    name
}

/// The temporary files of a request's uploads, removed when the request ends, however it ends.
#[derive(Default)]
struct Uploads(Vec<PathBuf>);

impl Drop for Uploads {
    fn drop(&mut self) {
        for file in &self.0 {
            let _ = std::fs::remove_file(file);
        }
    }
}

impl Uploads {
    /// Writes each file the form takes to a temporary file of its own in `dir`, readable by its
    /// owner alone, and gives each its `tmp_name`.
    fn write(form: &mut Form, body: &[u8], dir: &Path) -> Result<Uploads, Refusal> {
        let mut uploads = Uploads::default();
        for upload in form.uploads.iter_mut().filter(|u| u.error == 0) {
            let (path, mut file) = (0..100)
                .find_map(|_| {
                    let path = dir.join(OsStr::from_bytes(&temp_name()));
                    match std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .mode(0o600)
                        .open(&path)
                    {
                        Ok(file) => Some(Ok((path, file))),
                        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => None,
                        Err(e) => Some(Err(e)),
                    }
                })
                .unwrap_or_else(|| Err(io::ErrorKind::AlreadyExists.into()))
                .map_err(|_| Refusal::at(NO_TEMP_FILE, 0))?;
            uploads.0.push(path.clone());
            file.write_all(&body[upload.data.clone()])
                .map_err(|_| Refusal::at(NO_TEMP_FILE, 0))?;
            upload.tmp_name = path.into_os_string().into_vec();
        }
        Ok(uploads)
    }
}

/// A request's body read whole, and its form read off it as PHP's server reads it, each file it
/// takes written to its temporary file: what the request waits on before its page runs, with
/// when the body was in hand. A body PHP reads none of is left unread, its form only PHP's
/// warning.
async fn read_body(
    form: BodyForm,
    mut body: Incoming,
    dir: PathBuf,
    limits: Limits,
) -> Result<(Form, Uploads, Instant), Refusal> {
    if form.unread() {
        let read = Instant::now();
        return Ok((
            whp::read_form_in(&form, &[], &limits)?,
            Uploads::default(),
            read,
        ));
    }
    let mut bytes = Vec::new();
    while let Some(frame) = std::future::poll_fn(|cx| Pin::new(&mut body).poll_frame(cx)).await {
        let frame =
            frame.map_err(|e| Refusal::at(format!("a request body that broke off: {e}"), 0))?;
        if let Ok(data) = frame.into_data() {
            bytes.extend_from_slice(&data);
        }
        if bytes.len() as u64 > limits.post_max_size {
            return Err(Refusal::at("a body larger than post_max_size", 0));
        }
    }
    let read = Instant::now();
    tokio::task::spawn_blocking(move || {
        let mut form = whp::read_form_in(&form, &bytes, &limits)?;
        let uploads = Uploads::write(&mut form, &bytes, &dir)?;
        Ok((form, uploads, read))
    })
    .await
    .map_err(|e| Refusal::at(format!("reading a request body: {e}"), 0))?
}

/// One HTTP request: its page runs as one request on a task of its own, and the response's body
/// is the page as it goes out.
async fn answer(
    server: Server,
    remote: SocketAddr,
    seen: Arc<Mutex<Vec<u8>>>,
    req: Request<Incoming>,
) -> Result<Response<Body>, Infallible> {
    let head = take_head(&mut seen.lock().expect("a connection's bytes"));
    if let Some(r) = refusal(&req, head.as_ref()) {
        return Ok(refused(r, req.method()));
    }
    let head = head.expect("a request with no head is refused");
    let (path, query) = split_target(&head.target);
    let query = query.to_vec();
    let Some((segments, trailing)) = path_segments(path) else {
        let code = if path.starts_with(b"/") {
            StatusCode::BAD_REQUEST
        } else {
            StatusCode::NOT_FOUND
        };
        return Ok(status(code));
    };
    let (found, entry) = match entry(server.store, segments, trailing).await {
        Ok(Some(found)) => found,
        Ok(None) => return Ok(status(StatusCode::NOT_FOUND)),
        Err(r) => {
            eprintln!("{r}");
            return Ok(status(StatusCode::INTERNAL_SERVER_ERROR));
        }
    };
    let limits = Limits::of(server.settings);
    let form = match whp::body_form_in(req.method().as_str().as_bytes(), &head.headers, &limits) {
        Ok(form) => form,
        Err(r) => return Ok(refused(r.in_file(&head.target), req.method())),
    };
    let target = head.target.clone();
    let mut given = HttpRequest {
        document_root: server.store.root().as_os_str().as_bytes().to_vec(),
        remote_addr: remote.ip().to_string().into_bytes(),
        remote_port: remote.port(),
        software: SOFTWARE.into(),
        protocol: match req.version() {
            Version::HTTP_10 => b"HTTP/1.0".to_vec(),
            _ => b"HTTP/1.1".to_vec(),
        },
        server_name: server.addr.ip().to_string().into_bytes(),
        server_port: server.addr.port(),
        target: head.target,
        method: req.method().as_str().as_bytes().to_vec(),
        script_name: found.script_name,
        path_info: found.path_info,
        query,
        headers: head.headers,
        env: server.env.to_vec(),
        time: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default(),
        input_read: Some(Instant::now()),
        form: Form::default(),
    };
    let (to, frames) = unbounded_channel();
    let buffer = server.settings.quantity(b"output_buffering").unwrap_or(0);
    let mut sink = Frames::new(to, req.method() == Method::HEAD, buffer);
    let (head_to, head) = tokio::sync::oneshot::channel();
    let store = server.store;
    let plugins = server.plugins;
    let settings = server.settings;
    let dir = temp_dir(server.env);
    let body = req.into_body();
    let request = async move {
        // The body is read before the page, as one wait; its files go when the request ends.
        let mut uploads = Uploads::default();
        let mut waited = 0;
        let read = match form {
            None => Ok(()),
            Some(form) => {
                waited = 1;
                match tokio::spawn(read_body(form, body, dir, limits)).await {
                    Ok(Ok((form, written, read))) => {
                        given.form = form;
                        given.input_read = Some(read);
                        uploads = written;
                        Ok(())
                    }
                    Ok(Err(r)) => Err(r),
                    Err(e) => Err(Refusal::at(format!("reading a request body: {e}"), 0)),
                }
            }
        };
        let result = match read {
            Ok(()) => {
                let fill = host::Fill::Http(Box::new(given), head_to);
                match host::run(store, (plugins, settings), entry, &mut sink, fill).await {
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
            Err(r) => Err(host::Refused {
                refusal: r.in_file(&target),
                waits: waited,
            }),
        };
        drop(uploads);
        match &result {
            Ok(_) => sink.end(),
            Err(r) => {
                eprintln!("{}", r.refusal);
                sink.refuse(r.refusal.clone());
            }
        }
        result
    };
    #[cfg(feature = "round")]
    match server.log {
        Some(log) => crate::round::spawn_served(request, log),
        None => drop(tokio::spawn(request)),
    }
    #[cfg(not(feature = "round"))]
    drop(tokio::spawn(request));
    // The head goes once the request has sent it: when the first of its page leaves PHP's
    // output buffer, or when it ends. A request refused first is answered with the server's
    // own head, and its body breaks.
    let head = head.await.unwrap_or_else(|_| host::Head {
        server_error: false,
        content_type: content_type(server.settings),
    });
    let mut response = Response::new(Body::of(frames, true));
    if head.server_error {
        *response.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
    }
    if let Some(t) = head.content_type
        && let Ok(v) = hyper::header::HeaderValue::from_bytes(&t)
    {
        response.headers_mut().insert(CONTENT_TYPE, v);
    }
    Ok(response)
}

/// The `Content-type` the server's own settings give a page: `default_mimetype`, with
/// `default_charset` after a text type; none for no type.
fn content_type(settings: &whp::ini::Process) -> Option<Vec<u8>> {
    let mime = settings.get(b"default_mimetype").unwrap_or_default();
    if mime.is_empty() {
        return None;
    }
    let charset = settings.get(b"default_charset").unwrap_or_default();
    let mut t = mime.to_vec();
    if mime.len() >= 5 && mime[..5].eq_ignore_ascii_case(b"text/") && !charset.is_empty() {
        t.extend_from_slice(b"; charset=");
        t.extend_from_slice(charset);
    }
    Some(t)
}

/// Serves the store's directory at the server's address until the process is stopped.
pub async fn listen(server: Server) -> io::Result<()> {
    let listener = TcpListener::bind(server.addr).await?;
    eprintln!(
        "whp: serving {} at http://{}",
        server.store.root().display(),
        listener.local_addr()?
    );
    loop {
        let (stream, remote) = match listener.accept().await {
            Ok(accepted) => accepted,
            Err(e) => {
                eprintln!("whp: accepting a connection: {e}");
                continue;
            }
        };
        // A body's frames are small writes, and its last would wait on the client's delayed
        // acknowledgement of the one before: 40 ms on every request after a connection's first.
        if let Err(e) = stream.set_nodelay(true) {
            eprintln!("whp: a connection's delay: {e}");
        }
        tokio::spawn(async move {
            let seen = Arc::new(Mutex::new(Vec::new()));
            let stream = Recorded {
                stream,
                seen: seen.clone(),
            };
            let service = service_fn(move |req| answer(server, remote, seen.clone(), req));
            // A connection ends in an error when its client goes away or its body breaks; the
            // refusal that broke a body is already reported.
            let _ = http1::Builder::new()
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_its_request_did_not_end_is_broken() {
        let (to, mut frames) = unbounded_channel();
        let mut sink = Frames::new(to, false, 0);
        sink.write_all(b"so far").unwrap();
        sink.flush().unwrap();
        drop(sink);
        assert_eq!(
            frames.try_recv().unwrap().unwrap(),
            Bytes::from_static(b"so far")
        );
        assert!(frames.try_recv().unwrap().is_err());

        let (to, mut frames) = unbounded_channel();
        let mut sink = Frames::new(to, false, 0);
        sink.write_all(b"whole").unwrap();
        sink.flush().unwrap();
        sink.end();
        drop(sink);
        assert_eq!(
            frames.try_recv().unwrap().unwrap(),
            Bytes::from_static(b"whole")
        );
        assert!(frames.try_recv().is_err());
    }

    #[test]
    fn output_buffering_holds_the_page_until_its_buffer_fills() {
        let (to, mut frames) = unbounded_channel();
        let mut sink = Frames::new(to, false, 4);
        sink.write_all(b"abc").unwrap();
        sink.flush().unwrap();
        assert!(frames.try_recv().is_err());
        sink.write_all(b"d").unwrap();
        sink.write_all(b"e").unwrap();
        sink.flush().unwrap();
        assert_eq!(
            frames.try_recv().unwrap().unwrap(),
            Bytes::from_static(b"abcd")
        );
        sink.end();
        assert_eq!(
            frames.try_recv().unwrap().unwrap(),
            Bytes::from_static(b"e")
        );

        let (to, mut frames) = unbounded_channel();
        let mut sink = Frames::new(to, false, 1);
        sink.write_all(b"held whole").unwrap();
        sink.flush().unwrap();
        assert!(frames.try_recv().is_err());
        sink.end();
        assert_eq!(
            frames.try_recv().unwrap().unwrap(),
            Bytes::from_static(b"held whole")
        );
    }

    #[test]
    fn a_head_is_taken_as_it_was_sent() {
        let mut seen =
            b"\r\nGET /a?b HTTP/1.1\r\nX-T:   v  \r\nX-U:\tw\t\nX-E:\r\n\r\nGET /next".to_vec();
        let pair = |n: &str, v: &str| (n.as_bytes().to_vec(), v.as_bytes().to_vec());
        assert_eq!(
            take_head(&mut seen),
            Some(Head {
                target: b"/a?b".to_vec(),
                headers: vec![pair("X-T", "v  "), pair("X-U", "\tw\t"), pair("X-E", "")],
            })
        );
        assert_eq!(seen, b"GET /next");
        assert_eq!(take_head(&mut seen), None);
    }

    #[test]
    fn a_target_splits_as_phps_server_splits_it() {
        let split = |t: &str| {
            let (p, q) = split_target(t.as_bytes());
            (
                String::from_utf8_lossy(p).into_owned(),
                String::from_utf8_lossy(q).into_owned(),
            )
        };
        let pq = |p: &str, q: &str| (p.to_string(), q.to_string());
        assert_eq!(split("/d.php?a=1#frag"), pq("/d.php", "a=1"));
        assert_eq!(split("/d.php/a#x?y=1"), pq("/d.php/a", ""));
        assert_eq!(split("/d.php??a=1"), pq("/d.php", "a=1"));
        assert_eq!(split("/d.php?a?b=1"), pq("/d.php", "a?b=1"));
        assert_eq!(split("http://h.test/d.php?x=1"), pq("/d.php", "x=1"));
        assert_eq!(split("http://h.test"), pq("/", ""));
    }

    #[test]
    fn a_path_is_set_straight_as_phps_server_sets_it() {
        let segs = |p: &str| {
            path_segments(p.as_bytes()).map(|(s, t)| {
                let s: Vec<String> = s
                    .iter()
                    .map(|s| String::from_utf8_lossy(s).into_owned())
                    .collect();
                (s.join("/"), t)
            })
        };
        let st = |s: &str, t: bool| Some((s.to_string(), t));
        assert_eq!(segs("/sub/pag%65.php/a%20b"), st("sub/page.php/a b", false));
        assert_eq!(segs("//dump.php"), st("dump.php", false));
        assert_eq!(segs("/sub/../d.php"), st("d.php", false));
        assert_eq!(segs("/../d.php"), st("d.php", false));
        assert_eq!(segs("/%2e%2e/%2e%2e/etc/passwd"), st("etc/passwd", false));
        assert_eq!(segs("/d.php%2Fx"), st("d.php/x", false));
        assert_eq!(segs("/v.php/x/.."), st("v.php", true));
        assert_eq!(segs("/d.php/."), st("d.php", true));
        assert_eq!(segs("/sub/"), st("sub", true));
        assert_eq!(segs("/"), st("", true));
        assert_eq!(segs("/d.php%00x"), None);
        assert_eq!(segs("d.php"), None);
    }

    #[test]
    fn a_path_finds_its_page_as_phps_server_finds_it() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/serve");
        let found = |p: &str| {
            let (s, t) = path_segments(p.as_bytes()).unwrap();
            find(&root, &s, t).map(|f| {
                (
                    String::from_utf8(f.script_name).unwrap(),
                    f.path_info.map(|i| String::from_utf8(i).unwrap()),
                )
            })
        };
        let page = |s: &str, i: Option<&str>| Some((s.to_string(), i.map(str::to_string)));
        assert_eq!(found("/dump.php"), page("/dump.php", None));
        assert_eq!(
            found("/sub/page.php/extra"),
            page("/sub/page.php", Some("/extra"))
        );
        assert_eq!(
            found("/sub/page.php/x/y/"),
            page("/sub/page.php", Some("/x/y/"))
        );
        assert_eq!(found("/sub/page.php/"), page("/sub/page.php", Some("/")));
        assert_eq!(found("/sub"), page("/sub/index.php", None));
        assert_eq!(found("/sub/"), page("/sub/index.php", None));
        assert_eq!(found("/sub/page.php/.."), page("/sub/index.php", None));
        assert_eq!(found("/static.txt"), None);
        assert_eq!(found("/nope.php"), None);
        assert_eq!(found("/sub/nope"), None);
        assert_eq!(found("/"), None);
    }

    #[test]
    fn uploads_go_where_phps_server_puts_them() {
        let env = |v: Option<&str>| -> Vec<(Vec<u8>, Vec<u8>)> {
            v.map(|v| (b"TMPDIR".to_vec(), v.as_bytes().to_vec()))
                .into_iter()
                .collect()
        };
        assert_eq!(temp_dir(&env(None)), Path::new("/tmp"));
        assert_eq!(temp_dir(&env(Some(""))), Path::new("/tmp"));
        assert_eq!(temp_dir(&env(Some("/w/t"))), Path::new("/w/t"));
        assert_eq!(temp_dir(&env(Some("/w/t//"))), Path::new("/w/t"));
        assert_eq!(temp_dir(&env(Some("/"))), Path::new("/"));
        let name = temp_name();
        assert_eq!(name.len(), 22);
        assert!(name.starts_with(b"php"));
        assert!(
            name[3..16]
                .iter()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'v'))
        );
        assert!(name[16..].iter().all(u8::is_ascii_alphanumeric));
        assert_ne!(temp_name(), name);
    }
}
