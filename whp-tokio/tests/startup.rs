// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! What PHP's request startup warns of under `whp serve`, before the page: a source holding more
//! input variables than `max_input_vars`, a `POST` past `post_max_size`, a multipart body with no
//! boundary, and one holding more files than `max_file_uploads`. Each page's body is the one PHP
//! 8.5.13's `php -S` gave, the warning in the HTML form, or in the command line's under
//! `html_errors=0`, and in the server's log under `log_errors`.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// The directory the server serves, by its real path.
fn corpus() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/warnings/srv")
        .canonicalize()
        .unwrap()
}

/// A server the test started, stopped when the test lets go of it, whether it passed or not.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `whp serve` with `flags` on a port of its own, the lines it writes to stderr after its first
/// sent on, and its address.
fn serve(flags: &[&str]) -> (Server, mpsc::Receiver<String>, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_whp"))
        .arg("serve")
        .args(flags)
        .arg(corpus())
        .args(["--addr", "127.0.0.1:0"])
        .env("PHP_INI_SCAN_DIR", "")
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let first = lines.next().unwrap().unwrap();
    let addr = first.rsplit("http://").next().unwrap().to_string();
    let (to, from) = mpsc::channel();
    std::thread::spawn(move || {
        for line in lines.map_while(Result::ok) {
            if to.send(line).is_err() {
                break;
            }
        }
    });
    (Server(child), from, addr)
}

/// How long the test waits on the server for any one thing.
const PATIENCE: Duration = Duration::from_secs(20);

/// The body of the response to a request of `head` lines and `body`, sent whole on a connection
/// of its own, its chunks joined.
fn ask(addr: &str, head: &[String], body: &[u8]) -> Vec<u8> {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.set_read_timeout(Some(PATIENCE)).unwrap();
    let mut req = head.join("\r\n").into_bytes();
    req.extend_from_slice(b"\r\nConnection: close\r\n\r\n");
    req.extend_from_slice(body);
    stream.write_all(&req).unwrap();
    let mut got = Vec::new();
    // A server that answers before it has read the whole body may close the connection on what
    // it left unread; what it answered has come by then.
    let _ = stream.read_to_end(&mut got);
    let at = got.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    let (head, mut rest) = (
        String::from_utf8_lossy(&got[..at]).to_lowercase(),
        &got[at + 4..],
    );
    if !head.contains("transfer-encoding: chunked") {
        return rest.to_vec();
    }
    let mut out = Vec::new();
    loop {
        let eol = rest.windows(2).position(|w| w == b"\r\n").unwrap();
        let n =
            usize::from_str_radix(std::str::from_utf8(&rest[..eol]).unwrap().trim(), 16).unwrap();
        if n == 0 {
            return out;
        }
        out.extend_from_slice(&rest[eol + 2..eol + 2 + n]);
        rest = &rest[eol + 2 + n + 2..];
    }
}

/// A request line and its headers for the page, with `query`, by `method`.
fn head(method: &str, query: &str, headers: &[String]) -> Vec<String> {
    let mut h = vec![
        format!("{method} /startup.php{query} HTTP/1.1"),
        "Host: 127.0.0.1".to_string(),
    ];
    h.extend_from_slice(headers);
    h
}

/// The requests, each with what the page then counts in `$_GET`, `$_POST`, `$_COOKIE` and
/// `$_FILES`, and the warning's text.
fn cases() -> Vec<(Vec<String>, Vec<u8>, &'static str, &'static str)> {
    let vars = |p: &str, sep: &str| {
        (1..=1001)
            .map(|i| format!("{p}{i}={i}"))
            .collect::<Vec<_>>()
            .join(sep)
    };
    let form = "Content-Type: application/x-www-form-urlencoded".to_string();
    let exceeded = "Input variables exceeded 1000. To increase the limit change max_input_vars in \
                    php.ini.";
    let length = |n: usize| format!("Content-Length: {n}");
    let mut parts = String::new();
    for i in 1..=22 {
        parts.push_str(&format!(
            "--BB\r\nContent-Disposition: form-data; name=\"f{i}\"; filename=\"f{i}.txt\"\r\n\
             Content-Type: text/plain\r\n\r\nhello{i}\r\n"
        ));
    }
    parts.push_str("--BB\r\nContent-Disposition: form-data; name=\"field\"\r\n\r\nv\r\n--BB--\r\n");
    let q = vars("a", "&");
    vec![
        (
            head("GET", &format!("?{q}"), &[]),
            Vec::new(),
            "1000 0 0 0",
            exceeded,
        ),
        (
            head("POST", "", &[form.clone(), length(q.len())]),
            q.clone().into_bytes(),
            "0 1001 0 0",
            exceeded,
        ),
        (
            head("GET", "", &[format!("Cookie: {}", vars("c", "; "))]),
            Vec::new(),
            "0 0 1000 0",
            exceeded,
        ),
        (
            head("POST", "?g=1", &[form, length(8388609)]),
            Vec::new(),
            "1 0 0 0",
            "POST Content-Length of 8388609 bytes exceeds the limit of 8388608 bytes",
        ),
        (
            head(
                "POST",
                "?g=1",
                &["Content-Type: multipart/form-data".into(), length(3)],
            ),
            b"abc".to_vec(),
            "1 0 0 0",
            "Missing boundary in multipart/form-data POST data",
        ),
        (
            head(
                "POST",
                "",
                &[
                    "Content-Type: multipart/form-data; boundary=BB".into(),
                    length(parts.len()),
                ],
            ),
            parts.into_bytes(),
            "0 1 0 20",
            "Maximum number of allowable file uploads has been exceeded",
        ),
    ]
}

#[test]
fn the_request_startup_s_warnings_go_before_the_page_as_php_s_server_prints_them() {
    // Each set of flags with the form the warning is shown in: HTML, the command line's, or none
    // where `display_startup_errors` is off, the warning still logged and still the last error.
    let sets: [(&[&str], Option<bool>); 3] = [
        (&["-n"], Some(true)),
        (
            &["-n", "-d", "html_errors=0", "-d", "log_errors=1"],
            Some(false),
        ),
        (
            &["-n", "-d", "display_startup_errors=0", "-d", "log_errors=1"],
            None,
        ),
    ];
    for (flags, html) in sets {
        let (_server, log, addr) = serve(flags);
        for (head, body, counts, warning) in cases() {
            let got = ask(&addr, &head, &body);
            let text = format!("PHP Request Startup: {warning}");
            let shown = match html {
                Some(true) => format!(
                    "<br />\n<b>Warning</b>:  {text} in <b>Unknown</b> on line <b>0</b><br />\n"
                ),
                Some(false) => format!("\nWarning: {text} in Unknown on line 0\n"),
                None => String::new(),
            };
            let want = format!("{shown}page start\n{counts}\n2 {text} Unknown 0\nend\n");
            assert_eq!(
                String::from_utf8_lossy(&got),
                want,
                "{flags:?} {}",
                head[0].len()
            );
            if html != Some(true) {
                // The server's log line, after its date: `[Sat Nov 28 20:09:42 2026] `.
                let line = log.recv_timeout(PATIENCE).expect("the server's log line");
                let logged = format!("] PHP Warning:  {text} in Unknown on line 0");
                assert!(line.starts_with('[') && line.ends_with(&logged), "{line}");
                assert_eq!(
                    line.len(),
                    "[Sat Nov 28 20:09:42 2026]".len() + logged.len() - 1
                );
            }
        }
    }
}
