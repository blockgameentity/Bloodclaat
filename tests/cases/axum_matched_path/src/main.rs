//! `MatchedPath` read from the extensions by a layer: of a plain route, one with a capture, a nested one, one
//! asked by a wrong method, and none for a fallback; and `match` on the constants of `Method`.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;

use axum::Router;
use axum::extract::{MatchedPath, Path, Request};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{get, post};

async fn root() -> &'static str {
    "root"
}

async fn user(Path(id): Path<u64>) -> String {
    format!("user {id}")
}

async fn missing() -> StatusCode {
    StatusCode::NOT_FOUND
}

#[derive(Clone)]
struct RequestId(Arc<str>);

/// Puts an id among the request's extensions, its own or the one that came with it, and in the answer.
async fn request_id(mut request: Request, next: Next) -> Response {
    let inbound = request.headers().get("x-request-id").and_then(|value| value.to_str().ok()).map(|value| value.to_string());
    let id: Arc<str> = Arc::from(inbound.unwrap_or_else(|| "made".to_string()).as_str());
    request.extensions_mut().insert(RequestId(id.clone()));
    let mut response = next.run(request).await;
    if let Ok(value) = HeaderValue::from_str(&id) {
        response.headers_mut().insert("x-request-id", value);
    }
    response
}

fn method_str(method: &Method) -> &'static str {
    match *method {
        Method::GET => "GET",
        Method::POST => "POST",
        Method::HEAD => "HEAD",
        Method::PATCH | Method::DELETE => "CHANGE",
        _ => "OTHER",
    }
}

async fn told(request: Request, next: Next) -> Response {
    let method = method_str(request.method());
    let route = request.extensions().get::<MatchedPath>().map(|path| path.as_str().to_string());
    let id = request.extensions().get::<RequestId>().cloned();
    let mut response = next.run(request).await;
    let label = match route.as_deref() {
        Some(route) => format!("{method} {route}"),
        None => format!("{method} unmatched"),
    };
    response.headers_mut().insert("x-route", HeaderValue::from_str(&label).unwrap());
    response.headers_mut().insert("x-seen", HeaderValue::from_str(id.as_ref().map_or("", |id| &id.0)).unwrap());
    response
}

/// The answer to a request, without its date.
fn ask(address: &SocketAddr, method: &str, target: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(format!("{method} {target} HTTP/1.1\r\nhost: x\r\nconnection: close\r\n\r\n").as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

#[tokio::main]
async fn main() {
    let api = Router::new().route("/", get(root)).route("/users/{id}", get(user)).route("/new", post(root));
    let app = Router::new()
        .route("/", get(root))
        .nest("/api", api)
        .route("/files/{*rest}", get(root))
        .fallback(missing)
        .layer(middleware::from_fn(told))
        .layer(middleware::from_fn(request_id));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap() });
    for (method, target) in [("GET", "/"), ("HEAD", "/"), ("GET", "/api"), ("GET", "/api/users/7?q=1"), ("POST", "/api/new"), ("DELETE", "/api/users/7"), ("GET", "/files/a/b"), ("GET", "/other"), ("PUT", "/api/none")] {
        println!("{method} {target}: {}", ask(&address, method, target));
    }
}
