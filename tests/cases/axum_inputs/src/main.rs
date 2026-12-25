//! Requests that are malformed or at a limit, each on a connection of its own, and what `axum::serve`
//! answers them, to the byte but for the date.
//!
//! Left out: the requests the translation refuses and `hyper` takes, each listed in `docs/design.md`.

use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::time::Duration;

use axum::Router;
use axum::routing::{get, post};

async fn root() -> &'static str {
    "root"
}

async fn echo(body: String) -> String {
    format!("[{body}]")
}

/// What comes back for `sent`; with `end`, the client then says that it sends no more.
fn ask(address: &SocketAddr, sent: &str, end: bool) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    let _ = stream.write_all(sent.as_bytes());
    if end {
        let _ = stream.shutdown(Shutdown::Write);
    }
    let mut all: Vec<u8> = Vec::new();
    let mut buffer = [0u8; 1024];
    let over = loop {
        match stream.read(&mut buffer) {
            Ok(0) => break "closed",
            Ok(n) => all.extend_from_slice(&buffer[..n]),
            Err(_) => break "not closed",
        }
    };
    let text = String::from_utf8_lossy(&all);
    let kept = text.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|");
    format!("{kept} <{over}>")
}

fn post_with(headers: &str, body: &str) -> String {
    format!("POST /echo HTTP/1.1\r\nhost: x\r\nconnection: close\r\n{headers}\r\n{body}")
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(root)).route("/echo", post(echo));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let mut asked: Vec<String> = vec![
        post_with("content-length: 3\r\ncontent-length: 4\r\n", "abcd"),
        post_with("content-length: 3\r\ncontent-length: 3\r\n", "abc"),
        post_with("content-length: 3, 3\r\n", "abc"),
        post_with("content-length: +3\r\n", "abc"),
        post_with("content-length: -1\r\n", "abc"),
        post_with("content-length: 3a\r\n", "abc"),
        post_with("content-length:\r\n", "abc"),
        post_with("content-length: 99999999999999999999\r\n", "abc"),
        post_with("transfer-encoding: gzip\r\n", "abc"),
        post_with("transfer-encoding: chunked, gzip\r\n", "abc"),
        post_with("transfer-encoding: gzip, chunked\r\n", "3\r\nabc\r\n0\r\n\r\n"),
        post_with("Transfer-Encoding: CHUNKED\r\n", "3;x=y\r\nabc\r\n10\r\n0123456789abcdef\r\n0\r\nt: 1\r\n\r\n"),
        post_with("transfer-encoding: chunked\r\n", "zz\r\nabc\r\n0\r\n\r\n"),
        post_with("transfer-encoding: chunked\r\n", "3\r\nabcd\r\n0\r\n\r\n"),
        post_with("transfer-encoding: chunked\r\n", "3\nabc\n0\n\n"),
        post_with("transfer-encoding: chunked\r\n", "ffffffffffffffffff\r\nabc\r\n0\r\n\r\n"),
        post_with("expect: 100-continue\r\ncontent-length: 3\r\n", "abc"),
    ];
    for request in [
        "\r\n\r\nGET / HTTP/1.1\r\nconnection: close\r\n\r\n",
        "GET / HTTP/1.1\r\na: b\r\n c\r\nconnection: close\r\n\r\n",
        "GET / HTTP/1.1\r\na : b\r\nconnection: close\r\n\r\n",
        "GET / HTTP/1.1\r\n a: b\r\nconnection: close\r\n\r\n",
        "GET / HTTP/1.1\r\na(b): c\r\nconnection: close\r\n\r\n",
        "GET / HTTP/1.1\r\nno colon\r\nconnection: close\r\n\r\n",
        "GET / HTTP/1.1\r\na: b\rc\r\nconnection: close\r\n\r\n",
        "GET / HTTP/1.1\r\na: b\0c\r\nconnection: close\r\n\r\n",
        "GET / HTTP/1.1\r\na: ü\r\nconnection: close\r\n\r\n",
        "G(T / HTTP/1.1\r\nconnection: close\r\n\r\n",
        "get / HTTP/1.1\r\nconnection: close\r\n\r\n",
        "BREW / HTTP/1.1\r\nconnection: close\r\n\r\n",
        "GET  / HTTP/1.1\r\nconnection: close\r\n\r\n",
        "GET /a b HTTP/1.1\r\nconnection: close\r\n\r\n",
        "GET /ü HTTP/1.1\r\nconnection: close\r\n\r\n",
        "GET /\u{1} HTTP/1.1\r\nconnection: close\r\n\r\n",
        "GET http://other/ HTTP/1.1\r\nconnection: close\r\n\r\n",
        "OPTIONS * HTTP/1.1\r\nconnection: close\r\n\r\n",
        "GET / HTTP/2.0\r\n\r\n",
        "GET / HTTP/1.2\r\n\r\n",
        "GET / http/1.1\r\n\r\n",
        "GET /\r\n\r\n",
        "GET / HTTP/1.0\r\n\r\n",
        "GET / HTTP/1.1\r\n\r\nGET /nowhere HTTP/1.1\r\nconnection: close\r\n\r\n",
        "GET / HTTP/1.1\r\ncontent-length: 0\r\n\r\nrubbish\r\n\r\n",
    ] {
        asked.push(String::from(request));
    }
    asked.push(format!("GET / HTTP/1.1\r\nconnection: close\r\n{}\r\n", "a: b\r\n".repeat(99)));
    asked.push(format!("GET / HTTP/1.1\r\nconnection: close\r\n{}\r\n", "a: b\r\n".repeat(100)));
    asked.push(format!("GET /{} HTTP/1.1\r\nconnection: close\r\n\r\n", "a".repeat(65534)));
    for (at, request) in asked.iter().enumerate() {
        println!("{at}: {}", ask(&address, request, false));
    }
    let cut = ["GET / HTTP/1.1\r\nhost: x\r\n", "GET", "POST /echo HTTP/1.1\r\ncontent-length: 9\r\n\r\nabc"];
    for (at, request) in cut.iter().enumerate() {
        println!("cut {at}: {}", ask(&address, request, true));
    }
}
