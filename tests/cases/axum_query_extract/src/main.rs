//! `axum::extract::Query` inside extractors of the program: one for every type, as an API has it that shapes its
//! errors, and one that reads a type of its own beside the state. An address without a `?` asks for nothing.
//@ gaps-in: form_urlencoded percent-encoding serde serde_core serde_urlencoded itoa ryu

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::extract::rejection::QueryRejection;
use axum::extract::{FromRequestParts, Query, State};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Deserialize;

struct ApiQuery<T>(T);

impl<S, T> FromRequestParts<S> for ApiQuery<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match Query::<T>::from_request_parts(parts, state).await {
            Ok(Query(value)) => Ok(ApiQuery(value)),
            Err(rejection) => Err(refusal(rejection)),
        }
    }
}

fn refusal(rejection: QueryRejection) -> Response {
    let text = match rejection {
        QueryRejection::FailedToDeserializeQueryString(_) => "a parameter of another type",
        _ => "something else",
    };
    (StatusCode::BAD_REQUEST, text.to_string()).into_response()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Order {
    Newest,
    OldestFirst,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    limit: Option<u32>,
    #[serde(default)]
    with_closed: bool,
    search: Option<String>,
    order: Option<Order>,
}

#[derive(Deserialize)]
struct Key {
    key: String,
}

/// The key of an address, which has to be one of ten letters.
struct Known(String);

impl FromRequestParts<usize> for Known {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &usize) -> Result<Self, Self::Rejection> {
        let Ok(Query(given)) = Query::<Key>::from_request_parts(parts, state).await else {
            return Err(StatusCode::UNAUTHORIZED);
        };
        if given.key.len() == *state { Ok(Known(given.key)) } else { Err(StatusCode::FORBIDDEN) }
    }
}

async fn page(ApiQuery(page): ApiQuery<Page>) -> String {
    format!("{:?} {} {:?} {:?}", page.limit, page.with_closed, page.search, page.order)
}

async fn known(State(length): State<usize>, Known(key): Known, ApiQuery(again): ApiQuery<Key>) -> String {
    format!("{key} {} {length}", again.key)
}

/// The status line and the body of an answer.
fn ask(address: &SocketAddr, path: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(format!("GET {path} HTTP/1.1\r\nhost: x\r\nconnection: close\r\n\r\n").as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    format!("{} | {body}", head.lines().next().unwrap())
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/page", get(page)).route("/known", get(known)).with_state(10);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    for path in [
        "/page",
        "/page?",
        "/page?limit=20&withClosed=true",
        "/page?limit=20&limit=30",
        "/page?limit=",
        "/page?limit=-1",
        "/page?withClosed=1",
        "/page?search=a+b%20c%C3%A6&other=%FF",
        "/page?search=a?b=c&&order=oldest_first",
        "/page?order=none",
        "/known",
        "/known?key=short",
        "/known?key=0123456789",
        "/known?key=01234%2B6789",
        "/known?key=0123456789&key=0123456789",
    ] {
        println!("{path}: {}", ask(&address, path));
    }
}
