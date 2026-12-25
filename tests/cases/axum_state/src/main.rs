//! `axum`'s `State`: `with_state` on a router and on routers that are merged and nested, shared by
//! the requests, and a part of it through the program's own `FromRef`.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{FromRef, Path, State};
use axum::routing::{get, post};

struct Shared {
    name: String,
    hits: AtomicU64,
    log: Mutex<Vec<String>>,
}

#[derive(Clone)]
struct App {
    title: Title,
    seen: Arc<AtomicU64>,
}

#[derive(Clone)]
struct Title(String);

impl FromRef<App> for Title {
    fn from_ref(app: &App) -> Title {
        app.title.clone()
    }
}

async fn hit(State(shared): State<Arc<Shared>>) -> String {
    format!("{} {}", shared.name, shared.hits.fetch_add(1, Ordering::SeqCst) + 1)
}

async fn note(Path(n): Path<u32>, State(shared): State<Arc<Shared>>, body: String) -> String {
    let mut log = shared.log.lock().unwrap();
    log.push(format!("{n}:{body}"));
    log.join(",")
}

async fn title(State(title): State<Title>) -> String {
    title.0
}

async fn count(State(app): State<App>) -> String {
    format!("{} {}", app.title.0, app.seen.fetch_add(1, Ordering::SeqCst) + 1)
}

async fn plain() -> &'static str {
    "plain"
}

fn ask(address: &SocketAddr, method: &str, target: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let request = format!("{method} {target} HTTP/1.1\r\nhost: x\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{body}", body.len());
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

#[tokio::main]
async fn main() {
    let shared = Arc::new(Shared { name: String::from("first"), hits: AtomicU64::new(0), log: Mutex::new(Vec::new()) });
    let other = Arc::new(Shared { name: String::from("second"), hits: AtomicU64::new(100), log: Mutex::new(Vec::new()) });
    let app = App { title: Title(String::from("a title")), seen: Arc::new(AtomicU64::new(0)) };

    let second = Router::new().route("/hit", get(hit)).with_state(other);
    let parts = Router::new().route("/title", get(title)).route("/count", get(count)).with_state(app);
    let router = Router::new()
        .route("/hit", get(hit))
        .route("/note/{n}", post(note))
        .route("/plain", get(plain))
        .nest("/second", second)
        .merge(parts)
        .with_state(shared.clone());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    let asked = [
        ("GET", "/hit", ""),
        ("GET", "/second/hit", ""),
        ("GET", "/hit", ""),
        ("POST", "/note/1", "a"),
        ("POST", "/note/2", "b"),
        ("GET", "/title", ""),
        ("GET", "/count", ""),
        ("GET", "/count", ""),
        ("GET", "/second/hit", ""),
        ("GET", "/plain", ""),
    ];
    for (method, target, body) in asked {
        println!("{method} {target}: {}", ask(&address, method, target, body));
    }
    println!("{} {}", shared.hits.load(Ordering::SeqCst), shared.log.lock().unwrap().len());
}
