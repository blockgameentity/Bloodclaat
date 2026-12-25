//! `CorsLayer` on a router, a nest and a merge: what a preflight is answered, and what the headers
//! of every other answer get, in the order they are written.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::http::{HeaderName, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::extract::Request;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

fn listed() -> CorsLayer {
    let mut origins: Vec<HeaderValue> = ["https://a.example", "https://b.example"].iter().filter_map(|origin| origin.parse().ok()).collect();
    if let Ok(value) = "http://localhost:3000".parse() {
        origins.push(value);
    }
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, HeaderName::from_static("x-school-id")])
        .allow_credentials(true)
}

fn open() -> CorsLayer {
    CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any).expose_headers([header::ETAG])
}

async fn root() -> &'static str {
    "root"
}

async fn varied() -> Response {
    let mut response = (StatusCode::CREATED, "made").into_response();
    response.headers_mut().insert(header::VARY, HeaderValue::from_static("accept"));
    response.headers_mut().insert(header::ACCESS_CONTROL_ALLOW_CREDENTIALS, HeaderValue::from_static("no"));
    response.headers_mut().insert("x-after", HeaderValue::from_static("1"));
    response
}

async fn refuse(request: Request, next: Next) -> Response {
    if request.headers().contains_key("x-deny") {
        return (StatusCode::FORBIDDEN, "denied").into_response();
    }
    next.run(request).await
}

fn ask(address: &SocketAddr, method: &str, target: &str, header: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let request = format!("{method} {target} HTTP/1.1\r\nhost: x\r\n{header}connection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

#[tokio::main]
async fn main() {
    let public = Router::new().route("/open", get(root)).layer(open());
    let app = Router::new()
        .route("/", get(root))
        .route("/made", post(varied))
        // The CORS layer stands outside the one that refuses: a preflight gets past it.
        .layer(middleware::from_fn(refuse))
        .layer(listed())
        .nest("/public", public.clone())
        .merge(public);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let origins = ["", "origin: https://a.example\r\n", "origin: http://localhost:3000\r\n", "origin: https://evil.example\r\n", "origin: https://A.example\r\n"];
    let preflight = "access-control-request-method: POST\r\naccess-control-request-headers: x-other\r\n";
    for target in ["/", "/made", "/open", "/public/open", "/nowhere"] {
        for origin in origins {
            for method in ["GET", "POST", "HEAD"] {
                println!("{method} {target} {origin:?}: {}", ask(&address, method, target, origin));
            }
            println!("OPTIONS {target} {origin:?}: {}", ask(&address, "OPTIONS", target, origin));
            println!("preflight {target} {origin:?}: {}", ask(&address, "OPTIONS", target, &format!("{origin}{preflight}")));
            println!("denied {target} {origin:?}: {}", ask(&address, "GET", target, &format!("{origin}x-deny: 1\r\n")));
        }
    }
}
