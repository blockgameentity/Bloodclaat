//! Bodies longer than the server reads ahead: an upload that is ended by the ceilings of its own route while the
//! client still has more to send, `to_bytes` with a limit, a client that stops midway, what is left on a
//! connection after a long body, and `Body` made by the program.
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::multipart::Field;
use axum::extract::{DefaultBodyLimit, FromRequest, Multipart, Request};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, post};

const CEILING: usize = 150_000;

enum Refused {
    Unread(String),
    TooLarge(usize),
}

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        match self {
            Refused::Unread(why) => (StatusCode::BAD_REQUEST, why).into_response(),
            Refused::TooLarge(limit) => (StatusCode::PAYLOAD_TOO_LARGE, format!("over {limit}")).into_response(),
        }
    }
}

fn sum(data: &[u8]) -> u64 {
    data.iter().fold(7u64, |all, &byte| all.wrapping_mul(31).wrapping_add(u64::from(byte)))
}

async fn read_part(field: &mut Field<'_>, limit: usize) -> Result<Vec<u8>, Refused> {
    let mut all: Vec<u8> = Vec::new();
    while let Some(chunk) = field.chunk().await.map_err(|error| Refused::Unread(format!("no part: {}", error.body_text())))? {
        if all.len().saturating_add(chunk.len()) > limit {
            return Err(Refused::TooLarge(limit));
        }
        all.extend_from_slice(&chunk);
    }
    Ok(all)
}

async fn upload(request: Request) -> Result<String, Refused> {
    let mut parts = Multipart::from_request(request, &()).await.map_err(|error| Refused::Unread(format!("no parts: {error}")))?;
    let mut out = String::new();
    while let Some(mut field) = parts.next_field().await.map_err(|error| Refused::Unread(format!("no field: {}", error.body_text())))? {
        let name = field.name().unwrap_or("?").to_string();
        let bytes = read_part(&mut field, CEILING).await?;
        out.push_str(&format!("[{name} {} {}]", bytes.len(), sum(&bytes)));
    }
    Ok(out)
}

/// The names alone: what is in a part is passed over.
async fn names(mut parts: Multipart) -> Response {
    let mut out = String::new();
    loop {
        match parts.next_field().await {
            Ok(Some(field)) => out.push_str(field.name().unwrap_or("?")),
            Ok(None) => return out.into_response(),
            Err(error) => return (error.status(), format!("{out} then {}", error.body_text())).into_response(),
        }
    }
}

/// The first piece of each part, then the rest of it at once.
async fn halves(mut parts: Multipart) -> Result<String, StatusCode> {
    let mut out = String::new();
    while let Some(mut field) = parts.next_field().await.map_err(|error| error.status())? {
        let mut len = 0;
        if let Some(piece) = field.chunk().await.map_err(|error| error.status())? {
            len += piece.len();
        }
        let rest = field.bytes().await.map_err(|error| error.status())?;
        len += rest.len();
        out.push_str(&format!("[{len}]"));
    }
    Ok(out)
}

async fn limited(request: Request) -> Response {
    let (parts, body) = request.into_parts();
    match to_bytes(body, 100_000).await {
        Ok(bytes) => format!("{} {} {}", parts.method, bytes.len(), sum(&bytes)).into_response(),
        Err(error) => {
            let shown = format!("{error:?}");
            // Where in a chunk a client stopped is not kept.
            let shown = if shown.contains("chunk") || shown.contains("IncompleteBody") { "cut off" } else { &shown };
            (StatusCode::PAYLOAD_TOO_LARGE, format!("{error} {shown}")).into_response()
        }
    }
}

/// `DefaultBodyLimit` is for extractors: who reads the body itself has only the limit it gives.
async fn raw(request: Request) -> Result<String, StatusCode> {
    let bytes = to_bytes(request.into_body(), 3_000_000).await.map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    Ok(format!("{} {}", bytes.len(), sum(&bytes)))
}

async fn text(body: String) -> String {
    format!("{} {}", body.len(), sum(body.as_bytes()))
}

async fn unread() -> &'static str {
    "unread"
}

/// Turns away what has no key before any of the body is asked for, and gives the rest a body made anew.
async fn remade(request: Request, next: Next) -> Response {
    if !request.headers().contains_key("x-key") {
        return (StatusCode::UNAUTHORIZED, "no key").into_response();
    }
    let (parts, body) = request.into_parts();
    let Ok(bytes) = to_bytes(body, 200_000).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    let body = if bytes.is_empty() { Body::from("nothing") } else { Body::from(bytes) };
    next.run(Request::from_parts(parts, body)).await
}

/// Sends `sent` and reads one answer, with no word that no more will come.
fn answer(stream: &mut TcpStream, sent: &[u8]) -> String {
    // A server that has its answer may close before it has taken everything.
    let _ = stream.write_all(sent);
    read_answer(stream)
}

fn read_answer(stream: &mut TcpStream) -> String {
    let mut head = Vec::new();
    let mut one = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        match stream.read(&mut one) {
            Ok(1) => head.push(one[0]),
            _ => return format!("ended after {} bytes", head.len()),
        }
    }
    let head = String::from_utf8(head).unwrap();
    let length = head.lines().find_map(|line| line.strip_prefix("content-length: ")).map_or(0, |length| length.parse::<usize>().unwrap());
    let mut body = vec![0u8; length];
    stream.read_exact(&mut body).unwrap();
    format!("{} | {}", head.lines().next().unwrap(), String::from_utf8_lossy(&body))
}

fn head(path: &str, more: &str, length: Option<usize>) -> Vec<u8> {
    let length = length.map_or("transfer-encoding: chunked".to_string(), |length| format!("content-length: {length}"));
    format!("POST {path} HTTP/1.1\r\nhost: x\r\ncontent-type: multipart/form-data; boundary=B\r\n{more}{length}\r\n\r\n").into_bytes()
}

fn data(len: usize) -> Vec<u8> {
    // Line ends and dashes in plenty, so that pieces end in what may begin a boundary.
    b"ab\r\n--\r\r\n--A\r\n-".iter().copied().cycle().take(len).collect()
}

fn chunks(body: &[u8], size: usize, end: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for piece in body.chunks(size) {
        out.extend_from_slice(format!("{:x}\r\n", piece.len()).as_bytes());
        out.extend_from_slice(piece);
        out.extend_from_slice(b"\r\n");
    }
    if end {
        out.extend_from_slice(b"0\r\n\r\n");
    }
    out
}

fn part(name: &str, len: usize) -> Vec<u8> {
    [format!("--B\r\ncontent-disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(), &data(len), b"\r\n"].concat()
}

fn form(parts: &[(&str, usize)]) -> Vec<u8> {
    let mut out: Vec<u8> = parts.iter().flat_map(|(name, len)| part(name, *len)).collect();
    out.extend_from_slice(b"--B--\r\n");
    out
}

/// `body` with its length and in chunks, and after each a second request on the same connection.
fn whole(address: &SocketAddr, path: &str, more: &str, body: &[u8]) {
    let second = [head("/text", "", Some(3)), b"abc".to_vec()].concat();
    for size in [0usize, 7_001, 90_000] {
        let mut stream = TcpStream::connect(address).unwrap();
        let sent = if size == 0 { [head(path, more, Some(body.len())), body.to_vec()].concat() } else { [head(path, more, None), chunks(body, size, true)].concat() };
        let first = answer(&mut stream, &[sent, second.clone()].concat());
        println!("{path} {} by {size}: {first}; {}", body.len(), read_answer(&mut stream));
    }
}

/// The client says there is far more than it has sent, and waits.
fn endless(address: &SocketAddr, path: &str, more: &str, body: &[u8]) {
    for size in [0usize, 7_001] {
        let mut stream = TcpStream::connect(address).unwrap();
        let sent = if size == 0 { [head(path, more, Some(1 << 40)), body.to_vec()].concat() } else { [head(path, more, None), chunks(body, size, false)].concat() };
        println!("{path} endless by {size}: {}", answer(&mut stream, &sent));
    }
}

/// The client goes no further, and says so.
fn midway(address: &SocketAddr, path: &str, body: &[u8]) {
    for size in [0usize, 7_001] {
        let mut stream = TcpStream::connect(address).unwrap();
        let sent = if size == 0 { [head(path, "", Some(body.len() + 100_000)), body.to_vec()].concat() } else { [head(path, "", None), chunks(body, size, false)].concat() };
        stream.write_all(&sent).unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        println!("{path} midway by {size}: {}", read_answer(&mut stream));
    }
}

#[tokio::main]
async fn main() {
    let open = |route: MethodRouter| route.layer(DefaultBodyLimit::disable());
    let app = Router::new()
        .route("/upload", open(post(upload)))
        .route("/names", open(post(names)))
        .route("/halves", open(post(halves)))
        .route("/limited", open(post(limited)))
        .route("/text", open(post(text)))
        .route("/capped", post(text).layer(DefaultBodyLimit::max(2_500_000)))
        .route("/plain", post(unread))
        .route("/raw", post(raw))
        .route("/unread", open(post(unread)))
        .route("/remade", open(post(text)).layer(middleware::from_fn(remade)));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    for parts in [&[("a", 10usize)][..], &[("a", CEILING), ("b", 3), ("c", CEILING - 1)], &[("a", 65_300), ("b", 65_536), ("c", 0), ("d", 16_384)]] {
        for path in ["/upload", "/names", "/halves"] {
            whole(&address, path, "", &form(parts));
        }
    }
    for len in [0usize, 65_536, 65_537, 100_000] {
        whole(&address, "/limited", "", &data(len));
        whole(&address, "/text", "", &data(len));
        whole(&address, "/remade", "x-key: 1\r\n", &data(len));
    }
    whole(&address, "/raw", "", &data(2_600_000));
    whole(&address, "/capped", "", &data(2_500_000));

    // More than the ceiling of the route, of which the client never sends the end.
    endless(&address, "/upload", "", &part("a", CEILING + 40_000));
    endless(&address, "/upload", "", &[part("a", CEILING), part("b", CEILING + 40_000)].concat());
    endless(&address, "/limited", "", &data(140_000));
    endless(&address, "/capped", "", &data(2_600_000));
    endless(&address, "/raw", "", &data(3_100_000));
    endless(&address, "/remade", "x-key: 1\r\n", &data(240_000));
    endless(&address, "/remade", "", &data(100_000));
    endless(&address, "/unread", "", &data(100_000));

    // What takes no body answers before any of it is there.
    for (method, path) in [("POST", "/unread"), ("PUT", "/unread"), ("POST", "/nowhere"), ("POST", "/plain")] {
        for length in ["content-length: 5", "content-length: 3000000", "transfer-encoding: chunked"] {
            let mut stream = TcpStream::connect(address).unwrap();
            println!("{method} {path} {length}: {}", answer(&mut stream, format!("{method} {path} HTTP/1.1\r\nhost: x\r\n{length}\r\n\r\n").as_bytes()));
        }
    }

    let cut = [part("a", 100_000), b"--B\r\ncontent-disposition: form-data; name=\"b\"\r\n\r\n".to_vec(), data(70_000)].concat();
    midway(&address, "/upload", &cut);
    midway(&address, "/names", &cut);
    midway(&address, "/limited", &data(90_000));
    midway(&address, "/text", &data(90_000));
    midway(&address, "/text", &data(9_000));
}
