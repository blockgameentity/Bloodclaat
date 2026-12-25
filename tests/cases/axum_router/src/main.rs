//! `axum`'s `Router`: `route`, `merge`, `nest` and `fallback` with handlers that take nothing, a `Path`
//! or the body as a `String`, the answers their values make, asked over its own sockets.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{any, get, post};

async fn root() -> &'static str {
    "root"
}

async fn user(Path(id): Path<u64>) -> String {
    format!("user {id}")
}

async fn pair(Path((name, n)): Path<(String, i32)>) -> String {
    format!("{name} and {n}")
}

async fn echo(body: String) -> String {
    format!("echo {body}")
}

async fn rename(Path(id): Path<u8>, body: String) -> (StatusCode, String) {
    (StatusCode::CREATED, format!("{id} is now {body}"))
}

async fn gone() -> StatusCode {
    StatusCode::GONE
}

async fn nothing() {}

async fn missing() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "no such page")
}

async fn anything() -> &'static str {
    "any method"
}

async fn api_missing() -> &'static str {
    "no such api"
}

struct Refused(u32);

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        (StatusCode::FORBIDDEN, format!("refused {}", self.0)).into_response()
    }
}

async fn checked(Path(n): Path<u32>) -> Result<Html<String>, Refused> {
    if n > 9 {
        return Err(Refused(n));
    }
    Ok(Html(format!("<p>{n}</p>")))
}

async fn opaque(Path(yes): Path<bool>) -> impl IntoResponse {
    (StatusCode::ACCEPTED, if yes { "yes" } else { "no" })
}

/// The answer to a request, without its date.
fn ask(address: &SocketAddr, method: &str, target: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let request = format!("{method} {target} HTTP/1.1\r\nhost: x\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{body}", body.len());
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

fn items() -> Router {
    Router::new().route("/", get(root)).route("/{id}", get(user).post(rename))
}

#[tokio::main]
async fn main() {
    let api = Router::new().nest("/items", items()).route("/gone", get(gone)).fallback(api_missing);
    let app = Router::new()
        .route("/", get(root))
        .route("/users/{id}", get(user))
        .route("/users/{id}", post(rename))
        .route("/pairs/{name}/{n}", get(pair))
        .route("/echo", post(echo))
        .route("/nothing", get(nothing))
        .route("/any", any(anything))
        .route("/checked/{n}", get(checked))
        .route("/opaque/{yes}", get(opaque).fallback(anything))
        .merge(Router::new().route("/merged", get(root).put(echo)))
        .nest("/api", api)
        .fallback(missing);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let asked = [
        ("GET", "/", ""),
        ("HEAD", "/", ""),
        ("POST", "/", ""),
        ("GET", "/users/7", ""),
        ("GET", "/users/7?q=1", ""),
        ("GET", "/users/x", ""),
        ("POST", "/users/200", "ann"),
        ("POST", "/users/300", "ann"),
        ("DELETE", "/users/7", ""),
        ("GET", "/pairs/a%20b/-3", ""),
        ("GET", "/pairs/a/b", ""),
        ("POST", "/echo", "hello"),
        ("GET", "/nothing", ""),
        ("PATCH", "/any", ""),
        ("PUT", "/merged", "put"),
        ("GET", "/api/items", ""),
        ("GET", "/api/items/", ""),
        ("GET", "/api/items/5", ""),
        ("GET", "/api/gone", ""),
        ("GET", "/api/other", ""),
        ("GET", "/api", ""),
        ("GET", "/api/", ""),
        ("GET", "/other", ""),
        ("GET", "/checked/3", ""),
        ("GET", "/checked/30", ""),
        ("GET", "/opaque/true", ""),
        ("GET", "/opaque/1", ""),
        ("POST", "/opaque/true", ""),
    ];
    for (method, target, body) in asked {
        println!("{method} {target}: {}", ask(&address, method, target, body));
    }
}
