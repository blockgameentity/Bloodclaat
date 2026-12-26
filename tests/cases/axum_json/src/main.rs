//! `Json` as an answer, alone, with a status and behind `impl IntoResponse`, also from one function
//! to another, and a value that refuses to be written. What it writes is kept to what serde_json's
//! translation can: numbers, truth values and structs of them.
//@ gaps-in: memchr serde serde_core serde_json

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Json;
use axum::Router;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::{Serialize, Serializer};

#[derive(Serialize)]
struct Failure {
    code: u16,
}

#[derive(Serialize)]
struct Page {
    #[serde(rename = "nextCursor")]
    next: u64,
    total: i64,
    last: bool,
}

/// What `Serialize` refuses.
struct Unwritable(u32);

impl Serialize for Unwritable {
    fn serialize<S: Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom(format!("{} cannot be written", self.0)))
    }
}

struct Refused(u16);

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        (StatusCode::NOT_FOUND, Json(Failure { code: self.0 })).into_response()
    }
}

fn ok(page: Page) -> impl IntoResponse {
    (StatusCode::ACCEPTED, axum::Json(page))
}

fn page(total: i64) -> impl IntoResponse {
    page_with_cursor(total, 0)
}

fn page_with_cursor(total: i64, next: u64) -> impl IntoResponse {
    ok(Page { next, total, last: next == 0 })
}

fn made(code: u16) -> (StatusCode, Json<Failure>) {
    (StatusCode::CREATED, Json(Failure { code }))
}

async fn number() -> Json<u32> {
    Json(42)
}

async fn failure(Path(code): Path<u16>) -> Result<Json<Failure>, Refused> {
    if code == 0 {
        return Err(Refused(404));
    }
    let kept = Failure { code };
    Ok(Json(kept))
}

async fn new_failure() -> impl IntoResponse {
    made(7)
}

async fn listed(Path(n): Path<i64>) -> Result<impl IntoResponse, Refused> {
    if n > 3 {
        return Err(Refused(n as u16));
    }
    Ok(page(n))
}

async fn told(Path(n): Path<i64>) -> Result<Response, Refused> {
    if n > 1 {
        return Ok(page(-n).into_response());
    }
    Ok(page_with_cursor(n, 9).into_response())
}

async fn unwritable() -> impl IntoResponse {
    Json(Unwritable(3))
}

async fn unwritable_created() -> (StatusCode, Json<Unwritable>) {
    (StatusCode::CREATED, Json(Unwritable(4)))
}

/// The answer to a request, without its date.
fn ask(address: &SocketAddr, target: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(format!("GET {target} HTTP/1.1\r\nhost: x\r\nconnection: close\r\n\r\n").as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/number", get(number))
        .route("/failure/{code}", get(failure))
        .route("/new", get(new_failure))
        .route("/listed/{n}", get(listed))
        .route("/told/{n}", get(told))
        .route("/unwritable", get(unwritable))
        .route("/unwritable/created", get(unwritable_created));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    for target in ["/number", "/failure/3", "/failure/0", "/new", "/listed/2", "/listed/9", "/told/0", "/told/5", "/unwritable", "/unwritable/created"] {
        println!("{target}: {}", ask(&address, target));
    }
}
