//! `Read::take` of a reader given by value: the adapter ends with its statement, and the reader with it.

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

fn over() -> std::io::Result<(TcpStream, TcpStream)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let at = listener.local_addr()?;
    let near = TcpStream::connect(at)?;
    let (far, _) = listener.accept()?;
    Ok((near, far))
}

/// Says when the other end has closed.
fn closed(mut far: TcpStream) -> std::io::Result<usize> {
    let mut rest = Vec::new();
    let n = far.read_to_end(&mut rest)?;
    println!("closed after {n}");
    Ok(n)
}

fn buffered(limit: u64) -> std::io::Result<String> {
    let (near, mut far) = over()?;
    far.write_all(b"first\nsecond")?;
    far.shutdown(std::net::Shutdown::Write)?;
    let mut r = BufReader::new(near);
    let mut line = String::new();
    r.read_line(&mut line)?;
    let mut body = Vec::new();
    r.take(limit).read_to_end(&mut body)?;
    println!("read {} {}", line.trim_end(), body.len());
    closed(far)?;
    Ok(String::from_utf8_lossy(&body).into_owned())
}

/// The read gives up: the reader has ended where `?` leaves.
fn timed_out(far: &mut Option<TcpStream>) -> std::io::Result<usize> {
    let (near, other) = over()?;
    near.set_read_timeout(Some(std::time::Duration::from_millis(20)))?;
    *far = Some(other);
    let mut body = Vec::new();
    near.take(4).read_to_end(&mut body)?;
    println!("not reached");
    Ok(body.len())
}

fn files() -> std::io::Result<(usize, u64, usize)> {
    let f = File::open("/dev/zero")?;
    let mut body = Vec::new();
    f.take(5000).read_to_end(&mut body)?;
    let mut one = [7u8; 4];
    let n = File::open("/dev/zero")?.take(1).read(&mut one)?;
    let mut text = String::new();
    File::open("/dev/null")?.take(9).read_to_string(&mut text)?;
    Ok((body.len() + n, one.iter().map(|&b| b as u64).sum(), text.len()))
}

pub fn run() -> String {
    let a = buffered(3).map_err(|e| e.kind());
    let b = buffered(100).map_err(|e| e.kind());
    let mut far = None;
    let c = timed_out(&mut far).map_err(|e| e.kind());
    println!("answered {}", c.is_err());
    if let Some(far) = far {
        let _ = closed(far);
    }
    let d = files().map_err(|e| e.kind());
    format!("{a:?} {b:?} {c:?} {d:?}")
}
