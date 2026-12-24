//! A server that never answers `/never`, and says at `/closed` how many such requests the client has
//! hung up on.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};

static CLOSED: AtomicUsize = AtomicUsize::new(0);

fn serve(stream: TcpStream) -> std::io::Result<()> {
    let mut from = BufReader::new(stream.try_clone()?);
    let mut out = stream;
    loop {
        let mut first = String::new();
        if from.read_line(&mut first)? == 0 {
            return Ok(());
        }
        let path = first.split(' ').nth(1).unwrap_or("").to_string();
        loop {
            let mut line = String::new();
            if from.read_line(&mut line)? == 0 || line == "\r\n" {
                break;
            }
        }
        if path == "/never" {
            // Nothing more is sent by the client: the read ends when it hangs up.
            let mut rest = Vec::new();
            let _ = from.read_to_end(&mut rest);
            CLOSED.fetch_add(1, Ordering::SeqCst);
            return Ok(());
        }
        let body = if path == "/closed" { CLOSED.load(Ordering::SeqCst).to_string() } else { format!("at {path}") };
        write!(out, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len())?;
    }
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    println!("{}", listener.local_addr()?.port());
    std::io::stdout().flush()?;
    for stream in listener.incoming() {
        let stream = stream?;
        std::thread::spawn(move || serve(stream));
    }
    Ok(())
}
