//! The extractors of a request's head, `Method`, `Uri` and `HeaderMap`, beside `Path` and a body,
//! under a `nest` too.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::extract::Path;
use axum::http::{HeaderMap, Method, Uri};
use axum::routing::{any, post};

async fn what(method: Method, uri: Uri) -> String {
    format!("{} {} query {:?}", method.as_str(), uri.path(), uri.query())
}

async fn agent(headers: HeaderMap, Path(n): Path<u32>) -> String {
    let agent = headers.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("none");
    format!("{n} from {agent}, {} headers, x-seen {}", headers.len(), headers.contains_key("x-seen"))
}

async fn sent(method: Method, headers: HeaderMap, body: String) -> String {
    format!("{} {} bytes, typed {}", method.as_str(), body.len(), headers.contains_key("content-type"))
}

/// The answer to a request, without its date.
fn ask(address: &SocketAddr, method: &str, target: &str, header: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let request = format!("{method} {target} HTTP/1.1\r\nhost: x\r\n{header}connection: close\r\ncontent-length: {}\r\n\r\n{body}", body.len());
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

#[tokio::main]
async fn main() {
    let routes = Router::new().route("/what", any(what)).route("/agent/{n}", any(agent)).route("/sent", post(sent));
    let app = Router::new().nest("/in", routes).route("/what", any(what));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let asked = [
        ("GET", "/what?a=1&b=%20", "", ""),
        ("BREW", "/in/what?q", "", ""),
        ("GET", "/in/agent/3", "User-Agent: probe/1\r\nx-seen: a\r\nX-Seen: b\r\n", ""),
        ("GET", "/in/agent/4", "", ""),
        ("POST", "/in/sent", "content-type: text/plain\r\n", "hello"),
    ];
    for (method, target, header, body) in asked {
        println!("{method} {target}: {}", ask(&address, method, target, header, body));
    }
}
