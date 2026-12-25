//! A socket's address made into text by `to_string`, lent or not.
use std::net::{SocketAddr, TcpListener};

fn named(at: &SocketAddr) -> String {
    at.to_string()
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = listener.local_addr().unwrap();
    let text = at.to_string();
    println!("{}", text == format!("127.0.0.1:{}", at.port()));
    println!("{}", named(&at) == text);
    let fixed = SocketAddr::from(([10, 0, 0, 1], 8080));
    println!("{} {}", fixed.to_string(), named(&fixed).len());
}
