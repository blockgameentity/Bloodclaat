// A `deref` that lends a socket out of one variant, or out of a wrapper that another variant holds.
use std::net::{TcpListener, TcpStream};
use std::ops::Deref;

struct Wrapped<C, T> {
    conn: C,
    sock: T,
}

impl<C, T> Wrapped<C, T> {
    fn get_ref(&self) -> &T {
        &self.sock
    }
}

enum Stream {
    Plain(TcpStream),
    Tls(Wrapped<String, TcpStream>),
}

impl Deref for Stream {
    type Target = TcpStream;
    fn deref(&self) -> &TcpStream {
        match self {
            Stream::Plain(plain) => plain,
            Stream::Tls(tls) => tls.get_ref(),
        }
    }
}

fn main() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = l.local_addr().unwrap();
    let a = Stream::Plain(TcpStream::connect(at).unwrap());
    let b = Stream::Tls(Wrapped { conn: "tls".to_string(), sock: TcpStream::connect(at).unwrap() });
    println!("{} {}", a.peer_addr().unwrap() == at, b.peer_addr().unwrap() == at);
    if let Stream::Tls(w) = &b {
        println!("{}", w.conn);
    }
}
