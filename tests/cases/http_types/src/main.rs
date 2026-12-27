//! The `http` crate's types: what a client and a server share.

use http::header::{self, HeaderName};
use http::{HeaderMap, HeaderValue, Method, StatusCode};

mod derived;
mod iter;
mod message;
mod parts;
mod target;

fn show(map: &HeaderMap) {
    println!("{} {:?}", map.len(), map);
}

fn main() {
    let mut map = HeaderMap::new();
    map.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/plain"));
    map.append("x-a", HeaderValue::from_static("1"));
    map.append(header::HOST, HeaderValue::from_static("h"));
    map.append("X-A", HeaderValue::from_static("2"));
    show(&map);
    println!("{}", map.contains_key("content-type"));
    if let Some(v) = map.get(header::CONTENT_TYPE) {
        println!("{} {:?}", v.to_str().unwrap_or("?"), v);
    }
    println!("{}", map.get("missing").is_none());
    let old = map.insert("x-a", HeaderValue::from(7u64));
    println!("{:?}", old);
    show(&map);
    map.remove(header::CONTENT_TYPE);
    show(&map);
    let copy = map.clone();
    map.remove("x-a");
    show(&map);
    show(&copy);

    let name = HeaderName::from_static("x-made");
    println!("{name} {:?} {}", name, name.as_str());
    println!("{}", HeaderValue::from_str("a\r\nb").is_err());
    let odd = HeaderValue::from_bytes(b"a\"\xffb").unwrap();
    println!("{:?} {} {}", odd, odd.len(), odd.to_str().is_err());

    println!("{} {:?} {}", Method::GET, Method::DELETE, Method::POST.as_str());
    let method = Method::from_bytes(b"PROPFIND").unwrap();
    println!("{method} {} {}", method == Method::GET, Method::from_bytes(b"a b").is_err());

    for status in [StatusCode::OK, StatusCode::NOT_FOUND, StatusCode::from_u16(599).unwrap()] {
        println!("{status} {status:?} {} {}", status.as_u16(), status.is_client_error());
    }
    println!("{} {}", StatusCode::CREATED == StatusCode::OK, StatusCode::from_u16(99).is_err());
    println!("{:?}", StatusCode::IM_A_TEAPOT.canonical_reason());
    message::run();
    parts::run();
    target::run();
    iter::run();
    iter::compare();
    derived::run();
    derived::shown();
}
