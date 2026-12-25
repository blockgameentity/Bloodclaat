//! What a layer or a handler may not do yet: each is named, and no route is built with it left out.
// `axum` puts `MatchedPath` there itself, so answering `None` for it would be wrong.
//@ gap: an extension of type `axum::extract::MatchedPath`
//@ gap: a call that may drop a value with drop work
//@ gap: a handler that takes `std::Option`
//@ gap: the layer `axum::Extension`
//@ gap: call to http::extensions::remove

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{Extension, MatchedPath, Request};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;

#[derive(Clone)]
struct Stamp(u32);

#[derive(Clone)]
struct Holds(Arc<Mutex<u32>>);

async fn matched(request: Request, next: Next) -> Response {
    let _ = request.extensions().get::<MatchedPath>();
    next.run(request).await
}

async fn holding(mut request: Request, next: Next) -> Response {
    request.extensions_mut().insert(Holds(Arc::new(Mutex::new(1))));
    next.run(request).await
}

async fn taking(mut request: Request, next: Next) -> Response {
    let _ = request.extensions_mut().remove::<Stamp>();
    next.run(request).await
}

async fn maybe(stamp: Option<Extension<Stamp>>) -> String {
    stamp.map(|Extension(stamp)| stamp.0.to_string()).unwrap_or_default()
}

async fn root() -> &'static str {
    "root"
}

fn optional() -> Router {
    Router::new().route("/maybe", get(maybe))
}

fn layered() -> Router {
    Router::new().route("/", get(root)).layer(Extension(Stamp(1)))
}

fn guarded() -> Router {
    Router::new()
        .route("/", get(root))
        .layer(middleware::from_fn(matched))
        .layer(middleware::from_fn(holding))
        .layer(middleware::from_fn(taking))
}

fn main() {
    let _ = (optional(), layered(), guarded(), Holds(Arc::new(Mutex::new(2))).0);
    println!("built");
}
