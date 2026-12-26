//! `tower-http`'s `CatchPanicLayer` in a build with `panic=abort`, where it catches nothing: the
//! routes under it answer as without it.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, get};
use tower_http::catch_panic::CatchPanicLayer;

async fn hello() -> &'static str {
    "hello"
}

fn panicked(_payload: Box<dyn std::any::Any + Send>) -> Response {
    "panicked".into_response()
}

fn ask(address: &SocketAddr, target: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    write!(stream, "GET {target} HTTP/1.1\r\nhost: x\r\nconnection: close\r\n\r\n").unwrap();
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer);
    String::from_utf8_lossy(&answer).split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

#[tokio::main]
async fn main() {
    let one: MethodRouter = get(hello).layer(CatchPanicLayer::new());
    let shown = CatchPanicLayer::custom(panicked as fn(_) -> _);
    let catch = CatchPanicLayer::new();
    let app = Router::new().route("/one", one).route("/two", get(hello)).layer(catch).layer(shown);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for target in ["/one", "/two", "/three"] {
            println!("{target}: {}", ask(&address, target));
        }
        std::process::exit(0);
    });
    axum::serve(listener, app).await.unwrap();
}
