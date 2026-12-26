//! A request's id in a `task_local!` that a layer sets round what comes after it, read where an error becomes
//! an answer, which does not see the request.

use std::future::Future;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

tokio::task_local! {
    static CURRENT_ID: Arc<str>;
}

async fn with_id<F: Future>(id: Arc<str>, future: F) -> F::Output {
    CURRENT_ID.scope(id, future).await
}

fn current_id() -> String {
    CURRENT_ID.try_with(|id| id.to_string()).unwrap_or_default()
}

struct Refused(u64);

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        (StatusCode::NOT_FOUND, format!("no user {}, request {:?}", self.0, current_id())).into_response()
    }
}

async fn user(Path(id): Path<u64>) -> Result<String, Refused> {
    if id > 5 { Err(Refused(id)) } else { Ok(format!("user {id}, request {}", current_id())) }
}

async fn missing() -> Refused {
    Refused(0)
}

async fn request_id(request: Request, next: Next) -> Response {
    let inbound = request.headers().get("x-request-id").and_then(|value| value.to_str().ok()).map(|value| value.to_string());
    let Some(inbound) = inbound else { return next.run(request).await };
    let id: Arc<str> = Arc::from(inbound.as_str());
    let mut response = with_id(id.clone(), next.run(request)).await;
    if let Ok(value) = HeaderValue::from_str(&id) {
        response.headers_mut().insert("x-request-id", value);
    }
    response
}

/// Sends the requests on one connection, each with the id it is given, and answers what came without dates.
fn ask(address: &SocketAddr, requests: &[(&str, &str)]) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    for (n, (target, id)) in requests.iter().enumerate() {
        let id = if id.is_empty() { String::new() } else { format!("x-request-id: {id}\r\n") };
        let last = if n + 1 == requests.len() { "connection: close\r\n" } else { "" };
        stream.write_all(format!("GET {target} HTTP/1.1\r\nhost: x\r\n{id}{last}\r\n").as_bytes()).unwrap();
    }
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/users/{id}", get(user)).fallback(missing).layer(middleware::from_fn(request_id));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app.into_make_service()).await.unwrap() });
    println!("{}", ask(&address, &[("/users/3", "a-1")]));
    // The id of one request is not that of the next on the same connection.
    println!("{}", ask(&address, &[("/users/3", "a-2"), ("/users/4", ""), ("/users/9", "a-3"), ("/users/9", ""), ("/other", "a-4")]));
}
