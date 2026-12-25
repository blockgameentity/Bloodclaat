//! A host's addresses asked of the resolver: the first one taken and connected to. Only names that
//! stay on this machine.
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::time::Duration;

fn first(host: &str, port: u16) -> Result<SocketAddr, String> {
    let addr = (host, port)
        .to_socket_addrs()
        .map_err(|e| format!("resolving {host}: {e}"))?
        .next()
        .ok_or_else(|| format!("{host} has no address"))?;
    Ok(addr)
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let host = String::from("127.0.0.1");
    match first(&host, port) {
        Ok(addr) => {
            let mut to = TcpStream::connect_timeout(&addr, Duration::from_secs(2)).unwrap();
            to.write_all(b"hi").unwrap();
            let (mut from, _) = listener.accept().unwrap();
            let mut got = [0; 2];
            from.read_exact(&mut got).unwrap();
            println!("{:?} {}", got, addr.port() == port);
            println!("{}", format!("{addr}") == format!("127.0.0.1:{port}"));
        }
        Err(e) => println!("{e}"),
    }
    for addr in ("localhost", 80).to_socket_addrs().unwrap() {
        println!("{addr}");
    }
    let mut local = "localhost:81".to_socket_addrs().unwrap();
    println!("{}", local.next().map(|a| a.port()).unwrap_or(0));
    println!("{}", ("no such name", 1).to_socket_addrs().is_err());
}
