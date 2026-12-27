//! `http`'s types in structs that derive `PartialEq` and `Default`.
use http::{HeaderMap, HeaderValue, Method, StatusCode, Uri};
use std::io::Cursor;

#[derive(Default, PartialEq)]
struct Head {
    method: Method,
    uri: Uri,
    status: StatusCode,
    headers: HeaderMap,
}

#[derive(PartialEq, Eq)]
struct Kept {
    value: HeaderValue,
    other: Option<HeaderValue>,
}

#[derive(Default)]
struct Source {
    from: Cursor<Vec<u8>>,
}

pub fn run() {
    let mut a = Head::default();
    let mut b = Head::default();
    println!("{} {} {} {}", a.method, a.uri, a.status, a.headers.len());
    println!("{}", a == b);
    a.headers.append("x-a", HeaderValue::from_static("1"));
    a.headers.append("x-b", HeaderValue::from_static("2"));
    a.headers.append("x-a", HeaderValue::from_static("3"));
    b.headers.append("x-b", HeaderValue::from_static("2"));
    b.headers.append("x-a", HeaderValue::from_static("1"));
    println!("{}", a == b);
    b.headers.append("x-a", HeaderValue::from_static("3"));
    println!("{}", a == b);
    b.headers.insert("x-b", HeaderValue::from_static("4"));
    println!("{}", a == b);
    let kept = Kept { value: HeaderValue::from_static("v"), other: None };
    println!("{}", kept == Kept { value: HeaderValue::from_static("v"), other: None });
    println!("{}", kept == Kept { value: HeaderValue::from_static("v"), other: Some(HeaderValue::from_static("v")) });
    println!("{}", Source::default().from.position());
}

#[derive(Default, Debug)]
struct Answer {
    head: http::Response<()>,
}

pub fn shown() {
    let mut answer = Answer::default();
    println!("{:?}", http::Response::new("text"));
    answer.head.headers_mut().insert("x-a", HeaderValue::from_static("1"));
    println!("{answer:?}");
    let asked = http::Request::new(());
    println!("{asked:?}");
}
