//! `DefaultBodyLimit` and `tower-http`'s `RequestBodyLimitLayer`: where a body is one byte too
//! long, with its length said and in chunks, and which of several limits holds.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, post, put};
use tower_http::limit::RequestBodyLimitLayer;

const SMALL: usize = 8;

async fn length(body: String) -> String {
    body.len().to_string()
}

async fn prefixed(State(prefix): State<String>, body: String) -> String {
    format!("{prefix}{}", body.len())
}

async fn unread() -> &'static str {
    "unread"
}

async fn refuse(request: Request, next: Next) -> Response {
    if request.headers().contains_key("x-deny") {
        return (StatusCode::FORBIDDEN, "denied").into_response();
    }
    next.run(request).await
}

fn ask(address: &SocketAddr, method: &str, target: &str, header: &str, body: &[u8]) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let head = format!("{method} {target} HTTP/1.1\r\nhost: x\r\n{header}connection: close\r\n\r\n");
    let mut request = head.into_bytes();
    request.extend_from_slice(body);
    // A server that has its answer may close before it has taken everything.
    let _ = stream.write_all(&request);
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer);
    String::from_utf8_lossy(&answer).split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

fn sized(address: &SocketAddr, method: &str, target: &str, header: &str, size: usize) -> String {
    let body = vec![b'a'; size];
    ask(address, method, target, &format!("{header}content-length: {size}\r\n"), &body)
}

fn chunked(address: &SocketAddr, target: &str, pieces: &[usize]) -> String {
    let mut body = Vec::new();
    for &piece in pieces {
        body.extend_from_slice(format!("{piece:x}\r\n").as_bytes());
        body.extend(std::iter::repeat_n(b'b', piece));
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(b"0\r\n\r\n");
    ask(address, "POST", target, "transfer-encoding: chunked\r\n", &body)
}

#[tokio::main]
async fn main() {
    let nested: Router = Router::new()
        .route("/outer", post(length))
        // The limit nearest the handler holds, above the router's.
        .route("/inner", post(length).layer(DefaultBodyLimit::max(6)))
        .route("/state", post(prefixed))
        .layer(DefaultBodyLimit::max(4))
        .with_state("got ".to_string());
    let unlimited: MethodRouter = put(length).layer(DefaultBodyLimit::disable());
    let app = Router::new()
        .route("/default", post(length))
        // What is added after the layer is not under it.
        .route("/small", post(length).layer(DefaultBodyLimit::max(SMALL)).put(length).get(unread))
        .route("/any", post(length).layer(DefaultBodyLimit::disable()))
        .route("/ignores", post(unread).layer(DefaultBodyLimit::max(4)))
        .route("/hard", post(length).layer(RequestBodyLimitLayer::new(5)))
        .route("/hard-unread", post(unread).layer(RequestBodyLimitLayer::new(5)))
        // Both limits: the smaller one is met first.
        .route("/both", unlimited.layer(RequestBodyLimitLayer::new(7)))
        .route("/guarded", post(length).layer(RequestBodyLimitLayer::new(3)).layer(middleware::from_fn(refuse)))
        .nest("/nest", nested);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    for size in [0, 2097152, 2097153] {
        println!("default {size}: {}", sized(&address, "POST", "/default", "", size));
    }
    println!("default in chunks: {}", chunked(&address, "/default", &[2097152]));
    println!("default over in chunks: {}", chunked(&address, "/default", &[2097000, 153]));
    println!("any: {}", sized(&address, "POST", "/any", "", 2097153));
    println!("any in chunks: {}", chunked(&address, "/any", &[2097000, 153]));
    for size in [4, 5, 6, 7, 8, 9] {
        for target in ["/small", "/ignores", "/hard", "/hard-unread", "/nest/outer", "/nest/inner", "/nest/state"] {
            println!("POST {target} {size}: {}", sized(&address, "POST", target, "", size));
        }
        println!("PUT /small {size}: {}", sized(&address, "PUT", "/small", "", size));
        println!("PUT /both {size}: {}", sized(&address, "PUT", "/both", "", size));
    }
    for pieces in [&[2usize, 2][..], &[4, 1], &[3, 3], &[6, 1], &[4, 4], &[8, 1]] {
        for target in ["/small", "/ignores", "/hard", "/hard-unread", "/nest/outer", "/nest/inner"] {
            println!("chunks {target} {pieces:?}: {}", chunked(&address, target, pieces));
        }
    }
    for size in [3, 4] {
        println!("guarded {size}: {}", sized(&address, "POST", "/guarded", "", size));
        println!("guarded and denied {size}: {}", sized(&address, "POST", "/guarded", "x-deny: 1\r\n", size));
    }
    println!("405: {}", sized(&address, "DELETE", "/small", "", 9));
    println!("404: {}", sized(&address, "POST", "/nowhere", "", 9));
}
