//! A request and an answer: built, read and changed.

use http::{Method, Request, Response, StatusCode, header};

fn show(r: &Request<String>) {
    println!("{} {} {:?} {:?}", r.method(), r.uri(), r.headers(), r.body());
}

pub fn run() {
    let mut request = Request::builder()
        .method(Method::POST)
        .uri("http://example.org/a?b=1")
        .header(header::ACCEPT, "text/html")
        .header("x-a", "1")
        .body(String::from("hello"))
        .unwrap();
    show(&request);
    request.headers_mut().insert("x-a", http::HeaderValue::from_static("2"));
    request.body_mut().push('!');
    show(&request);
    println!("{:?} {}", request.uri().query(), request.uri().path());
    let body = request.into_body();
    println!("{body}");

    println!("{}", Request::builder().method("GET").header("bad name", "v").body(()).is_err());
    match Request::builder().header("ok", "a\nb").body(()) {
        Ok(_) => println!("built"),
        Err(e) => println!("{e} {e:?}"),
    }

    let bytes: Vec<u8> = vec![1, 2];
    let mut answer = Response::builder().status(404u16).header("x-b", "y").body(bytes).unwrap();
    println!("{} {:?} {}", answer.status(), answer.headers(), answer.body().len());
    *answer.status_mut() = StatusCode::OK;
    println!("{}", answer.status().is_success());
    let plain = Response::new("text");
    println!("{} {} {}", plain.status(), plain.headers().len(), plain.body());
    let seven: u32 = 7;
    let made = Request::new(seven);
    println!("{} {} {}", made.method(), made.uri(), made.body());
}
