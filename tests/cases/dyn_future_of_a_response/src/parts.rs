//! A message taken apart and put together again, and what its target says.

use http::request::Parts;
use http::{HeaderValue, Request, Response, StatusCode, Uri};

fn who(parts: &Parts) -> String {
    format!("{} {} {:?} {}", parts.method, parts.uri.path(), parts.uri.query(), parts.headers.len())
}

pub fn run() {
    let request = Request::builder().uri("/a/b?x=1").header("x-a", "1").body(String::from("in")).unwrap();
    let (mut parts, body) = request.into_parts();
    println!("{} {body}", who(&parts));
    parts.headers.insert("x-b", HeaderValue::from_static("2"));
    let again = Request::from_parts(parts, body);
    println!("{:?} {}", again.headers(), again.body());

    let answer = Response::builder().status(StatusCode::CREATED).body(String::from("out")).unwrap();
    let (mut head, body) = answer.into_parts();
    head.status = StatusCode::ACCEPTED;
    let answer = Response::from_parts(head, body);
    println!("{} {}", answer.status(), answer.body());

    let target = Uri::from_static("http://h:8/p?q=2");
    println!("{} {:?} {}", target.path(), target.query(), target);
}
