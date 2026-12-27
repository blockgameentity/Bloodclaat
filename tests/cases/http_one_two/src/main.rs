//! `http` 1.2, which refuses and knows other things than the 1.6 that most programs here have.
use http::header::HeaderName;
use http::{HeaderValue, Method, StatusCode, Uri};

fn main() {
    for name in ["GET", "POST", "PUT", "DELETE", "HEAD", "OPTIONS", "CONNECT", "PATCH", "TRACE", "QUERY", "PROPFIND", "A#B"] {
        let method = Method::from_bytes(name.as_bytes()).unwrap();
        println!("{method} {} {}", method.is_safe(), method.is_idempotent());
    }
    for text in ["plain", "caf\u{e9}", "a\nb"] {
        println!("{text:?} {:?} {:?}", HeaderValue::from_str(text), HeaderValue::try_from(String::from(text)));
        println!("  {:?}", format!("/{text}").parse::<Uri>());
    }
    println!("{:?} {:?}", HeaderName::from_bytes(b"a\"b"), HeaderName::from_static("a\"b"));
    for code in [102, 103, 425, 426] {
        let status = StatusCode::from_u16(code).unwrap();
        println!("{status} {:?}", status.canonical_reason());
    }
}
