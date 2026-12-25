//! `from_fn` and `from_fn_with_state` round routes, method routers, a nest and a merge: the order the
//! layers run in, what they see of a request, what they change of an answer and where they stop one.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{any, get, post};

struct Shared {
    seen: AtomicU64,
}

async fn root() -> &'static str {
    "root"
}

async fn user(Path(id): Path<u64>) -> String {
    format!("user {id}")
}

async fn echo(body: String) -> String {
    format!("echo {body}")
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

async fn counted(State(shared): State<Arc<Shared>>, request: Request, next: Next) -> Response {
    let n = shared.seen.fetch_add(1, Ordering::SeqCst);
    let mut response = next.run(request).await;
    response.headers_mut().insert("x-count", HeaderValue::from(n));
    response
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
    let shared = Arc::new(Shared { seen: AtomicU64::new(0) });
    let api = Router::new()
        .route("/users/{id}", get(user))
        .route("/echo", post(echo).layer(middleware::from_fn(guard)))
        .layer(middleware::from_fn(inner));
    let guarded = Router::new()
        .route("/guarded", get(root))
        .route("/every", any(root))
        .layer(middleware::from_fn(guard))
        .layer(middleware::from_fn_with_state(shared.clone(), counted));
    let app = Router::new()
        .route("/", get(root))
        .nest("/api", api)
        .merge(guarded)
        .fallback(missing)
        .layer(middleware::from_fn(outer))
        .route("/bare", get(root));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let asked = [
        ("GET", "/", "", ""),
        ("HEAD", "/", "", ""),
        ("POST", "/", "", ""),
        ("GET", "/bare", "", ""),
        ("GET", "/api/users/7?q=1", "", ""),
        ("PUT", "/api/users/7", "", ""),
        ("POST", "/api/echo", "", "hello"),
        ("POST", "/api/echo", "x-deny: 1\r\n", "hello"),
        ("GET", "/api/echo", "", ""),
        ("GET", "/api/other", "", ""),
        ("GET", "/guarded", "", ""),
        ("GET", "/guarded", "x-deny: 1\r\n", ""),
        ("PATCH", "/every", "", ""),
        ("GET", "/other", "", ""),
    ];
    for (method, target, header, body) in asked {
        println!("{method} {target}: {}", ask(&address, method, target, header, body));
    }
    println!("counted {}", shared.seen.load(Ordering::SeqCst));
}
