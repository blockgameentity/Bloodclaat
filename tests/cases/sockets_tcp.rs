use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};

fn talk() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    println!("{}", addr.port() > 0);
    let mut client = TcpStream::connect(addr)?;
    let (mut server, peer) = listener.accept()?;
    println!("{}", peer.port() == client.local_addr()?.port());
    client.set_nodelay(true)?;
    client.write_all(b"GET /\r\n")?;
    client.shutdown(Shutdown::Write)?;
    let mut request = Vec::new();
    server.read_to_end(&mut request)?;
    println!("{request:?}");
    write!(server, "{} bytes", request.len())?;
    drop(server);
    let mut answer = String::new();
    client.read_to_string(&mut answer)?;
    println!("{answer}");
    let host = format!("127.0.0.1:{}", addr.port());
    drop(listener);
    println!("{}", TcpStream::connect(&host).unwrap_err());
    println!("{}", TcpStream::connect("nowhere").unwrap_err());
    println!("{}", TcpListener::bind("127.0.0.1:x").unwrap_err());
    Ok(())
}

fn main() {
    if let Err(e) = talk() {
        println!("{e}");
    }
}
