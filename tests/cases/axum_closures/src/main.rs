//! Closures as middleware and as handlers: with the state, the request and `next`, one that hands on to a
//! function, one that lets a request through only with its key, and handlers with and without a path.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, Ordering};

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

struct Shared {
    seen: Arc<AtomicU64>,
    key: String,
    /// With it the state is no value that each may have a copy of.
    log: Mutex<Vec<String>>,
}

async fn root() -> &'static str {
    "root"
}

async fn counted(seen: Arc<AtomicU64>, request: Request, next: Next) -> Response {
    let n = seen.fetch_add(1, Ordering::SeqCst);
    let mut response = next.run(request).await;
    response.headers_mut().insert("x-count", HeaderValue::from(n));
    response
}

/// The answer to a request, without its date.
fn ask(address: &SocketAddr, target: &str, header: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(format!("GET {target} HTTP/1.1\r\nhost: x\r\n{header}connection: close\r\n\r\n").as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

#[tokio::main]
async fn main() {
    let shared = Arc::new(Shared { seen: Arc::new(AtomicU64::new(0)), key: "k1".to_string(), log: Mutex::new(Vec::new()) });
    let locked = Router::new().route("/locked", get(root)).layer(middleware::from_fn_with_state(
        shared.clone(),
        |State(shared): State<Arc<Shared>>, request: Request, next: Next| async move {
            let given = request.headers().get("x-key").and_then(|value| value.to_str().ok()).unwrap_or("");
            shared.log.lock().unwrap().push(given.to_string());
            if given != shared.key {
                return (StatusCode::UNAUTHORIZED, "no key").into_response();
            }
            next.run(request).await
        },
    ));
    let app = Router::new()
        .route("/", get(root))
        .route("/plain", get(|| async { "plain" }))
        .route("/twice/{n}", get(|Path(n): Path<u32>| async move { format!("{}", n * 2) }))
        .merge(locked)
        .layer(middleware::from_fn_with_state(shared.clone(), |State(shared): State<Arc<Shared>>, request, next| async move {
            counted(shared.seen.clone(), request, next).await
        }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    for (target, header) in [("/", ""), ("/plain", ""), ("/twice/21", ""), ("/twice/x", ""), ("/locked", ""), ("/locked", "x-key: k2\r\n"), ("/locked", "x-key: k1\r\n"), ("/none", "")] {
        println!("{target}: {}", ask(&address, target, header));
    }
    println!("counted {}, keys {}", shared.seen.load(Ordering::SeqCst), shared.log.lock().unwrap().join(","));
}
