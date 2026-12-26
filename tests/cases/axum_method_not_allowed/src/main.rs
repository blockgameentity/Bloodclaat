//! `Router::method_not_allowed_fallback`: the routes it is for, those that keep a fallback of their own, and the
//! layers put round a router before and after it.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::extract::{Path, Request};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{any, get};

async fn root() -> &'static str {
    "root"
}

async fn user(Path(id): Path<u64>) -> String {
    format!("user {id}")
}

async fn refused() -> (StatusCode, &'static str) {
    (StatusCode::METHOD_NOT_ALLOWED, "not this way")
}

async fn own() -> &'static str {
    "own"
}

async fn missing() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "no such page")
}

async fn inner(request: Request, next: Next) -> Response {
    let path = String::from(request.uri().path());
    let mut response = next.run(request).await;
    response.headers_mut().append("x-order", HeaderValue::from_static("inner"));
    response.headers_mut().append("x-inner-path", HeaderValue::from_str(&path).unwrap());
    response
}

async fn outer(request: Request, next: Next) -> Response {
    let path = String::from(request.uri().path());
    let mut response = next.run(request).await;
    response.headers_mut().append("x-order", HeaderValue::from_static("outer"));
    response.headers_mut().append("x-outer-path", HeaderValue::from_str(&path).unwrap());
    response
}

async fn guard(request: Request, next: Next) -> Result<Response, (StatusCode, &'static str)> {
    if request.headers().contains_key("x-deny") {
        return Err((StatusCode::FORBIDDEN, "denied"));
    }
    Ok(next.run(request).await)
}

/// The answer to a request, without its date.
fn ask(address: &SocketAddr, method: &str, target: &str, header: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let request = format!("{method} {target} HTTP/1.1\r\nhost: x\r\n{header}connection: close\r\ncontent-length: {}\r\n\r\n{body}", body.len());
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

#[tokio::main]
async fn main() {
    let api = Router::new()
        .route("/users/{id}", get(user))
        .route("/own", get(root).fallback(own))
        .layer(middleware::from_fn(inner));
    let guarded = Router::new().route("/guarded", get(root)).layer(middleware::from_fn(guard));
    let app = Router::new()
        .route("/", get(root))
        .route("/every", any(root))
        .nest("/api", api)
        .merge(guarded)
        .fallback(missing)
        .method_not_allowed_fallback(refused)
        .route("/late", get(root))
        .layer(middleware::from_fn(outer));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let asked = [
        ("GET", "/", "", ""),
        ("POST", "/", "", "x"),
        ("HEAD", "/", "", ""),
        ("PATCH", "/every", "", ""),
        ("GET", "/api/users/7", "", ""),
        ("PUT", "/api/users/7?q=1", "", ""),
        ("PUT", "/api/own", "", ""),
        ("POST", "/guarded", "", ""),
        ("POST", "/guarded", "x-deny: 1\r\n", ""),
        ("GET", "/guarded", "x-deny: 1\r\n", ""),
        ("POST", "/late", "", ""),
        ("POST", "/other", "", ""),
    ];
    for (method, target, header, body) in asked {
        println!("{method} {target}: {}", ask(&address, method, target, header, body));
    }
}
