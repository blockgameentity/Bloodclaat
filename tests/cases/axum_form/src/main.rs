//! `axum::Form` as a handler's last argument, of types that hold texts: a login form and a ticket. What is no
//! form, too long or not all there is answered as `axum` does, before the handler.
//@ gaps-in: form_urlencoded percent-encoding serde serde_core serde_urlencoded itoa ryu
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::extract::{DefaultBodyLimit, State};
use axum::http::HeaderMap;
use axum::routing::{any, post};
use axum::{Form, Router};
use serde::Deserialize;

#[derive(Deserialize)]
struct Login {
    #[serde(default)]
    username: String,
    password: String,
    #[serde(default)]
    redirect: Option<String>,
    #[serde(rename = "csrfToken")]
    csrf: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ticket {
    ticket: String,
}

async fn login(State(by): State<u32>, headers: HeaderMap, Form(form): Form<Login>) -> String {
    format!("{by} {} {}/{} {:?} {:?}", headers.len(), form.username, form.password, form.redirect.as_deref(), form.csrf)
}

async fn redeem(Form(form): Form<Ticket>) -> String {
    format!("{form:?}")
}

fn ask(address: &SocketAddr, method: &str, path: &str, kind: &str, body: &[u8]) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let kind = if kind.is_empty() { String::new() } else { format!("content-type: {kind}\r\n") };
    let mut request = format!("{method} {path} HTTP/1.1\r\nhost: x\r\n{kind}connection: close\r\ncontent-length: {}\r\n\r\n", body.len()).into_bytes();
    request.extend_from_slice(body);
    stream.write_all(&request).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap_or((&answer, ""));
    format!("{} | {body}", head.lines().next().unwrap_or("nothing"))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/login", post(login)).route("/ticket", any(redeem)).layer(DefaultBodyLimit::max(80)).with_state(7);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let form = "application/x-www-form-urlencoded";
    let bodies: [&[u8]; 11] = [
        b"username=a+b&password=%C3%A6%26&redirect=%2Fx%3Fy&csrfToken=t",
        b"password=p",
        b"password=p&redirect=&other=1&other=2",
        b"username=a",
        b"",
        b"&&password",
        b"password=1&password=2",
        b"password=%FF%zz\xff",
        b"username=a&username=b",
        b"csrf=1&password=p",
        b"password=longer than the eighty bytes that the limit of this router lets a body have here",
    ];
    for body in bodies {
        println!("{}: {}", String::from_utf8_lossy(body), ask(&address, "POST", "/login", form, body));
    }
    for kind in ["", "text/plain", "application/x-www-form-urlencoded; charset=utf-8", "Application/X-WWW-Form-Urlencoded", "multipart/form-data"] {
        println!("{kind}: {}", ask(&address, "POST", "/login", kind, b"password=p"));
    }
    for (method, path, kind, body) in [
        ("POST", "/ticket", form, "ticket=1"),
        ("POST", "/ticket?ticket=2", form, "ticket=1"),
        ("POST", "/ticket?ticket=2", form, ""),
        ("POST", "/ticket", form, "ticket=1&more=2"),
        ("PUT", "/ticket", form, "a.b%60c=2"),
        ("GET", "/ticket?ticket=3", "", ""),
        ("GET", "/ticket", "", ""),
        ("GET", "/ticket?x=3", "", ""),
        ("HEAD", "/ticket?ticket=3", "", ""),
        ("GET", "/login", "", ""),
    ] {
        println!("{method} {path} {body}: {}", ask(&address, method, path, kind, body.as_bytes()));
    }
}
