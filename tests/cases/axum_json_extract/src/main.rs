//! `axum::Json` inside an extractor of the program, which tells its rejections apart: a content type that is
//! not JSON, text that is not, JSON of another shape, and a body that is too large.
//@ gaps-in: itoa memchr serde serde_core serde_json zmij

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, FromRequest, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use serde::Deserialize;

#[derive(Deserialize)]
struct Login {
    name: String,
    #[serde(default)]
    tries: u8,
    tags: Option<Vec<String>>,
}

struct GivenLogin(Login);

impl<S: Send + Sync> FromRequest<S> for GivenLogin {
    type Rejection = (StatusCode, String);

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<Login>::from_request(request, state).await {
            Ok(axum::Json(login)) => Ok(GivenLogin(login)),
            Err(rejection) => Err(refusal(rejection)),
        }
    }
}

fn refusal(rejection: JsonRejection) -> (StatusCode, String) {
    let (status, text) = match rejection {
        JsonRejection::JsonSyntaxError(_) => (400, "not JSON"),
        JsonRejection::JsonDataError(_) => (422, "another shape"),
        JsonRejection::MissingJsonContentType(_) => (415, "say that it is JSON"),
        JsonRejection::BytesRejection(_) => (413, "no body"),
        _ => (400, "something else"),
    };
    (StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), text.to_string())
}

async fn login(GivenLogin(login): GivenLogin) -> String {
    format!("{} {} {:?}", login.name, login.tries, login.tags)
}

/// One for every type, as an API has it that shapes its errors.
struct ApiJson<T>(T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(request, state).await {
            Ok(axum::Json(value)) => Ok(ApiJson(value)),
            Err(rejection) => Err(refusal(rejection).into_response()),
        }
    }
}

#[derive(Deserialize)]
struct Point {
    x: i32,
    y: i32,
}

async fn shaped(ApiJson(login): ApiJson<Login>) -> String {
    format!("shaped {} {}", login.name, login.tries)
}

async fn moved(State(by): State<i32>, ApiJson(point): ApiJson<Point>) -> String {
    format!("{} {}", point.x + by, point.y + by)
}

/// The status line and the body of an answer.
fn ask(address: &SocketAddr, path: &str, kind: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let kind = if kind.is_empty() { String::new() } else { format!("content-type: {kind}\r\n") };
    stream.write_all(format!("POST {path} HTTP/1.1\r\nhost: x\r\n{kind}connection: close\r\ncontent-length: {}\r\n\r\n{body}", body.len()).as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    format!("{} | {body}", head.lines().next().unwrap())
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", post(login)).route("/shaped", post(shaped)).route("/moved", post(moved)).layer(DefaultBodyLimit::max(64)).with_state(10);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let json = "application/json";
    for (kind, body) in [
        (json, r#"{"name":"a","tries":3,"tags":["x","y"]}"#),
        (json, r#"{"tags":null,"name":"\u00e6","more":[1,{}]} "#),
        (json, ""),
        (json, "{"),
        (json, r#"{"name":"a"} x"#),
        (json, r#"{"name":1}"#),
        (json, r#"{"tries":3}"#),
        (json, r#"{"name":"a","tries":300}"#),
        (json, r#"{"name":"a","name":"b"}"#),
        (json, "[]"),
        ("", r#"{"name":"a"}"#),
        ("text/plain", r#"{"name":"a"}"#),
        ("Application/JSON; charset=utf-8", r#"{"name":"a"}"#),
        ("application/vnd.x+json", r#"{"name":"a"}"#),
        ("application/json; charset", r#"{"name":"a"}"#),
        (json, r#"{"name":"a name that makes the body longer than the 64 bytes it may have"}"#),
    ] {
        println!("{kind} {body}: {}", ask(&address, "/", kind, body));
    }
    for (path, body) in [
        ("/shaped", r#"{"name":"a","tries":3}"#),
        ("/shaped", r#"{"x":1,"y":2}"#),
        ("/moved", r#"{"x":1,"y":2}"#),
        ("/moved", r#"{"name":"a"}"#),
        ("/moved", "[1,2]"),
        ("/moved", "{,"),
    ] {
        println!("{path} {body}: {}", ask(&address, path, json, body));
    }
}
