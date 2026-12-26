//! `Json` of `json!` values as answers: lists, texts, numbers and values of the program put in them.
//@ gaps-in: itoa memchr serde serde_core serde_json zmij

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Json;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize)]
struct Item {
    id: u32,
    name: String,
    tags: Vec<String>,
    note: Option<String>,
}

struct Refused(String);

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        (StatusCode::NOT_FOUND, Json(json!({ "error": self.0, "code": 404 }))).into_response()
    }
}

fn ok(data: Value) -> impl IntoResponse {
    (StatusCode::OK, axum::Json(json!({ "success": true, "data": data })))
}

fn page(items: Vec<Value>, total: i64) -> impl IntoResponse {
    page_with_cursor(items, total, None)
}

fn page_with_cursor(items: Vec<Value>, total: i64, next: Option<String>) -> impl IntoResponse {
    ok(json!({ "items": items, "nextCursor": next, "total": total }))
}

fn made(item: Item) -> (StatusCode, Json<Item>) {
    (StatusCode::CREATED, Json(item))
}

async fn version() -> Json<Value> {
    Json(json!({ "version": "1.2", "parts": [1, 2.5, "x\n\"y\""] }))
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
    Ok(page((0..n).map(|i| json!({ "i": i })).collect(), n))
}

async fn told(Path(n): Path<i64>) -> Result<Response, Refused> {
    if n > 1 {
        return Ok(ok(json!(n)).into_response());
    }
    Ok(page_with_cursor(vec![], n, Some("c1".to_string())).into_response())
}

struct ApiState {
    client: Option<Arc<String>>,
}

/// Two keys written by index into an object, as a sign-in page is told which doors are open.
async fn methods(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    let open = state.client.is_some();
    let mut data = json!({ "remote": open, "local": true });
    if !open {
        data["reason_code"] = Value::String("not_configured".to_string());
        data["reason"] = Value::String("Not configured on this server. Use the other login.".to_string());
    }
    (StatusCode::OK, Json(json!({ "success": true, "data": data })))
}

fn doors(state: Arc<ApiState>) -> Router {
    Router::new().route("/methods", get(methods)).with_state(state)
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
        .route("/unwritable", get(unwritable))
        .nest("/closed", doors(Arc::new(ApiState { client: None })))
        .nest("/open", doors(Arc::new(ApiState { client: Some(Arc::new("c".to_string())) })));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let asked = tokio::task::spawn_blocking(move || {
        for target in ["/version", "/item/3", "/item/0", "/new", "/listed/2", "/listed/9", "/told/0", "/told/5", "/unwritable", "/closed/methods", "/open/methods"] {
            println!("{target}: {}", ask(&address, target));
        }
    });
    asked.await.unwrap();
}
