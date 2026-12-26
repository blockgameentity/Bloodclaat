//! `Json` of structs of an API as answers: text, numbers, `Option`, lists, a tuple and maps in maps, renamed
//! fields, an envelope, and a map whose keys serde_json refuses.
//@ gaps-in: itoa memchr serde serde_core serde_json zmij

use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
struct Item {
    id: u32,
    name: String,
    tags: Vec<String>,
    note: Option<String>,
}

#[derive(Serialize)]
struct Failure {
    error: String,
    code: u16,
}

#[derive(Serialize)]
struct Version {
    version: &'static str,
    parts: (i32, f64, String),
}

#[derive(Serialize)]
struct Page {
    items: Vec<Item>,
    #[serde(rename = "nextCursor")]
    next: Option<String>,
    total: i64,
}

#[derive(Serialize)]
struct Report {
    title: String,
    scores: BTreeMap<String, BTreeMap<String, Option<i64>>>,
    limits: BTreeMap<u32, Vec<bool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<String>,
    ratio: f64,
}

#[derive(Serialize)]
struct Envelope {
    success: bool,
    data: Page,
}

struct Refused(String);

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        (StatusCode::NOT_FOUND, Json(Failure { error: self.0, code: 404 })).into_response()
    }
}

fn ok(data: Page) -> impl IntoResponse {
    (StatusCode::OK, axum::Json(Envelope { success: true, data }))
}

fn page(items: Vec<Item>, total: i64) -> impl IntoResponse {
    page_with_cursor(items, total, None)
}

fn page_with_cursor(items: Vec<Item>, total: i64, next: Option<String>) -> impl IntoResponse {
    ok(Page { items, next, total })
}

fn made(item: Item) -> (StatusCode, Json<Item>) {
    (StatusCode::CREATED, Json(item))
}

async fn version() -> Json<Version> {
    Json(Version { version: "1.2", parts: (1, 2.5, "x\n\"y\"".to_string()) })
}

async fn item(Path(id): Path<u32>) -> Result<Json<Item>, Refused> {
    if id == 0 {
        return Err(Refused("no item 0".to_string()));
    }
    Ok(Json(Item { id, name: format!("item {id}"), tags: vec!["a".to_string(), "æ".to_string()], note: None }))
}

async fn new_item() -> impl IntoResponse {
    made(Item { id: 7, name: "new".to_string(), tags: Vec::new(), note: Some("n".to_string()) })
}

async fn listed(Path(n): Path<i64>) -> Result<impl IntoResponse, Refused> {
    if n > 3 {
        return Err(Refused(format!("{n} is too many")));
    }
    Ok(page((0..n).map(|i| Item { id: i as u32, name: format!("n{i}"), tags: Vec::new(), note: None }).collect(), n))
}

async fn told(Path(n): Path<i64>) -> Result<Response, Refused> {
    if n > 1 {
        return Ok(ok(Page { items: Vec::new(), next: None, total: n }).into_response());
    }
    Ok(page_with_cursor(vec![], n, Some("c1".to_string())).into_response())
}

async fn report(Path(n): Path<i64>) -> Json<Report> {
    let mut inner = BTreeMap::new();
    inner.insert("first".to_string(), Some(n));
    inner.insert("none".to_string(), None);
    let mut scores = BTreeMap::new();
    scores.insert("b\u{1}".to_string(), inner);
    scores.insert("a".to_string(), BTreeMap::new());
    let limits = BTreeMap::from([(7, vec![true, false]), (2, Vec::new())]);
    Json(Report { title: "tab\tquote\"".to_string(), scores, limits, hint: if n > 0 { Some("h".to_string()) } else { None }, ratio: n as f64 / 4.0 })
}

/// A key that is no text is refused when it is written.
async fn unwritable() -> impl IntoResponse {
    let mut by_pair: HashMap<(u8, u8), u8> = HashMap::new();
    by_pair.insert((1, 2), 3);
    Json(by_pair)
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
        .route("/version", get(version))
        .route("/item/{id}", get(item))
        .route("/new", get(new_item))
        .route("/listed/{n}", get(listed))
        .route("/told/{n}", get(told))
        .route("/report/{n}", get(report))
        .route("/unwritable", get(unwritable));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let asked = tokio::task::spawn_blocking(move || {
        for target in ["/version", "/item/3", "/item/0", "/new", "/listed/2", "/listed/9", "/told/0", "/told/5", "/report/0", "/report/-9000000000", "/report/3", "/unwritable"] {
            println!("{target}: {}", ask(&address, target));
        }
    });
    asked.await.unwrap();
}
