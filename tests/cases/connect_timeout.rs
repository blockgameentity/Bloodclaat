//! `TcpStream::connect_timeout` to an address made of its parts.
use std::io::ErrorKind;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

fn reach(addr: &SocketAddr, limit: Duration) -> Result<bool, ErrorKind> {
    TcpStream::connect_timeout(addr, limit)
        .map(|s| s.peer_addr().is_ok_and(|p| p.port() == addr.port()))
        .map_err(|e| e.kind())
}

pub fn run() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    let open = reach(&addr, Duration::from_secs(5));
    let zero = reach(&addr, Duration::ZERO);
    drop(listener);
    let closed = reach(&addr, Duration::from_millis(1500));
    format!("{} {open:?} {zero:?} {closed:?}", addr == SocketAddr::from(([127, 0, 0, 1], port)))
}
