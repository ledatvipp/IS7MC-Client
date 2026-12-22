//! Loopback half of the Authorization Code + PKCE flow (RFC 8252 §7.3): the temporary
//! `http://localhost:<port>/callback` listener, its response page, and the PKCE helpers.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use rand::RngCore;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio::time::Instant;
use url::Url;

/// Browsers may attach every `localhost` cookie to the callback, next to a long `code`.
const MAX_REQUEST_BYTES: usize = 64 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_OPEN_CONNECTIONS: usize = 16;

/// What the browser brought back for this login's `state`.
pub(crate) enum Callback {
    Code(String),
    Declined,
}

pub(crate) struct Loopback {
    v4: TcpListener,
    v6: Option<TcpListener>,
    pub(crate) port: u16,
}

impl Loopback {
    pub(crate) async fn bind() -> io::Result<Self> {
        let v4 = TcpListener::bind("127.0.0.1:0").await?;
        let port = v4.local_addr()?.port();
        // `localhost` resolves to `::1` first on many systems, so serve both when possible.
        let v6 = TcpListener::bind(("::1", port)).await.ok();
        Ok(Self { v4, v6, port })
    }

    async fn accept(&self) -> io::Result<TcpStream> {
        let accepted = match &self.v6 {
            Some(v6) => tokio::select! {
                r = self.v4.accept() => r,
                r = v6.accept() => r,
            },
            None => self.v4.accept().await,
        };
        accepted.map(|(stream, _)| stream)
    }

    /// Serves connections until one carries this login's `state`, or `None` at `deadline`.
    /// Browsers open idle preconnects, so each connection is read on its own task.
    pub(crate) async fn wait_for_callback(
        &self,
        state: &str,
        deadline: Instant,
    ) -> Option<Callback> {
        let state: Arc<str> = state.into();
        let mut connections = JoinSet::new();
        loop {
            tokio::select! {
                () = tokio::time::sleep_until(deadline) => return None,
                accepted = self.accept(), if connections.len() < MAX_OPEN_CONNECTIONS => {
                    match accepted {
                        Ok(stream) => {
                            connections.spawn(serve(stream, Arc::clone(&state)));
                        }
                        Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
                    }
                }
                Some(done) = connections.join_next() => {
                    if let Ok(Some(callback)) = done {
                        return Some(callback);
                    }
                }
            }
        }
    }
}

/// Reads up to the end of the request headers; `None` for an oversized or closed request.
async fn read_request(stream: &mut TcpStream) -> Option<String> {
    let mut request = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = stream.read(&mut chunk).await.ok()?;
        if n == 0 || request.len() + n > MAX_REQUEST_BYTES {
            return None;
        }
        request.extend_from_slice(&chunk[..n]);
    }
    Some(String::from_utf8_lossy(&request).into_owned())
}

async fn serve(mut stream: TcpStream, expected_state: Arc<str>) -> Option<Callback> {
    let request = tokio::time::timeout(REQUEST_TIMEOUT, read_request(&mut stream))
        .await
        .ok()??;
    let Some((code, state, oauth_error)) = parse_oauth_callback_request(&request) else {
        reply(
            &mut stream,
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        )
        .await;
        return None;
    };

    if state.as_deref() != Some(expected_state.as_ref()) {
        let page = build_oauth_html_response(
            false,
            "Phiên đăng nhập không hợp lệ",
            "Hãy quay lại IS7MC Launcher và đăng nhập lại.",
        );
        reply(&mut stream, &page).await;
        return None;
    }

    match code.filter(|_| oauth_error.is_none()) {
        Some(code) => {
            let page = build_oauth_html_response(
                true,
                "Đã nhận đăng nhập Microsoft",
                "Đóng tab này và quay lại IS7MC Launcher để hoàn tất.",
            );
            reply(&mut stream, &page).await;
            Some(Callback::Code(code))
        }
        None => {
            let page = build_oauth_html_response(
                false,
                "Đăng nhập đã bị hủy",
                "Đóng tab này và quay lại IS7MC Launcher để thử lại.",
            );
            reply(&mut stream, &page).await;
            Some(Callback::Declined)
        }
    }
}

async fn reply(stream: &mut TcpStream, response: &str) {
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
}

pub(crate) fn generate_pkce_pair() -> (String, String) {
    let mut verifier_bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut verifier_bytes);
    let verifier = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(verifier_bytes);
    let challenge = compute_pkce_s256_challenge(&verifier);
    (verifier, challenge)
}

pub(crate) fn compute_pkce_s256_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest)
}

pub(crate) fn generate_oauth_state() -> String {
    let mut bytes = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// `(code, state, error)` of a `GET /callback?...` request.
pub(crate) fn parse_oauth_callback_request(
    request_head: &str,
) -> Option<(Option<String>, Option<String>, Option<String>)> {
    let first_line = request_head.lines().next()?;
    let mut parts = first_line.split_whitespace();
    let method = parts.next()?;
    let target = parts.next()?;
    if method != "GET" || !(target == "/callback" || target.starts_with("/callback?")) {
        return None;
    }
    let parsed = Url::parse(&format!("http://localhost{target}")).ok()?;
    let mut code = None;
    let mut state = None;
    let mut error = None;
    for (k, v) in parsed.query_pairs() {
        match k.as_ref() {
            "code" => code = Some(v.into_owned()),
            "state" => state = Some(v.into_owned()),
            "error" => error = Some(v.into_owned()),
            _ => {}
        }
    }
    Some((code, state, error))
}

pub(crate) fn build_oauth_html_response(ok: bool, title: &str, subtitle: &str) -> String {
    let accent = if ok { "#F5A524" } else { "#F87171" };
    let body = format!(
        "<!doctype html><html lang=\"vi\"><head><meta charset=\"utf-8\"><title>IS7MC Launcher</title>\
<style>body{{margin:0;background:#05060B;color:#F8FAFC;font-family:'Segoe UI',system-ui,sans-serif;\
display:grid;place-items:center;min-height:100vh}}.card{{max-width:440px;padding:32px;\
border:1px solid rgba(245,158,11,.28);border-top:3px solid {accent};background:#080B13;text-align:center}}\
.badge{{font-size:11px;letter-spacing:.2em;font-weight:700;color:{accent};margin-bottom:12px}}\
h1{{margin:0 0 10px;font-size:22px}}p{{margin:0;color:#94A3B8;font-size:14px;line-height:1.6}}</style></head>\
<body><div class=\"card\"><div class=\"badge\">IS7MC LAUNCHER</div><h1>{title}</h1>\
<p>{subtitle}</p></div></body></html>"
    );
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\
Cache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    )
}
