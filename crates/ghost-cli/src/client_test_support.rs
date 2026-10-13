use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

pub(super) struct Fixture {
    pub(super) base_url: String,
    request: Arc<Mutex<String>>,
}

impl Fixture {
    /// Accept one connection, record the raw request, reply, close.
    /// `extra_headers` must include trailing `\r\n` per line (or be empty).
    pub(super) fn spawn(status_line: &str, extra_headers: &str, body: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fixture listener");
        let addr = listener.local_addr().expect("fixture local addr");
        let request: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
        let request_clone = Arc::clone(&request);
        let response = format!(
            "HTTP/1.1 {}\r\ncontent-length: {}\r\nconnection: close\r\n{}\r\n{}",
            status_line,
            body.len(),
            extra_headers,
            body
        );
        thread::spawn(move || {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut raw: Vec<u8> = Vec::new();
            let mut buf = [0u8; 4096];
            let mut header_end: Option<usize> = None;
            loop {
                let n = match stream.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(_) => break,
                };
                raw.extend_from_slice(&buf[..n]);
                if header_end.is_none() {
                    if let Some(pos) = find_subsequence(&raw, b"\r\n\r\n") {
                        header_end = Some(pos + 4);
                    }
                }
                if let Some(end) = header_end {
                    let head = String::from_utf8_lossy(&raw[..end]).to_ascii_lowercase();
                    let content_length = head
                        .find("content-length:")
                        .and_then(|i| head[i + 15..].split("\r\n").next())
                        .and_then(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    if raw.len() >= end + content_length {
                        break;
                    }
                }
                if raw.len() > 1024 * 1024 {
                    break;
                }
            }
            *request_clone.lock().unwrap() = String::from_utf8_lossy(&raw).into_owned();
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        });
        Self {
            base_url: format!("http://{}", addr),
            request,
        }
    }

    pub(super) fn await_request(&self) -> String {
        for _ in 0..300 {
            let captured = self.request.lock().unwrap().clone();
            if !captured.is_empty() {
                return captured;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("fixture received no request");
    }
}
