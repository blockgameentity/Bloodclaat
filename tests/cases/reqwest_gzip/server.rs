//! `/ENCODING/FAULT` answers `hello` in that encoding, whether it was asked for or not, and says in
//! `x-asked` what was asked for.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

const GZIP: &[u8] = &[0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x07, 0x00, 0x86, 0xa6, 0x10, 0x36, 0x05, 0x00, 0x00, 0x00];
const DEFLATE: &[u8] = &[0x78, 0x9c, 0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x07, 0x00, 0x06, 0x2c, 0x02, 0x15];
const BROTLI: &[u8] = &[0x0b, 0x02, 0x80, 0x68, 0x65, 0x6c, 0x6c, 0x6f, 0x03];
const ZSTD: &[u8] = &[0x28, 0xb5, 0x2f, 0xfd, 0x04, 0x58, 0x29, 0x00, 0x00, 0x68, 0x65, 0x6c, 0x6c, 0x6f, 0xa3, 0x6d, 0x9f, 0x88];

fn serve(stream: TcpStream) -> std::io::Result<()> {
    let mut out = stream.try_clone()?;
    let mut lines = BufReader::new(stream).lines();
    let first = lines.next().unwrap_or(Ok(String::new()))?;
    let mut asked = String::from("nothing");
    for line in lines {
        let line = line?;
        if line.is_empty() {
            break;
        }
        if let Some(what) = line.to_lowercase().strip_prefix("accept-encoding:") {
            asked = what.trim().to_string();
        }
    }
    let head = first.starts_with("HEAD ");
    let path = first.split(' ').nth(1).unwrap_or("").trim_start_matches('/').to_string();
    let (named, fault) = path.split_once('/').unwrap_or((&path, ""));
    let mut body = match named {
        "gzip" | "GZIP" => GZIP.to_vec(),
        "deflate" => DEFLATE.to_vec(),
        "br" => BROTLI.to_vec(),
        "zstd" => ZSTD.to_vec(),
        _ => b"hello".to_vec(),
    };
    let last = body.len() - 1;
    match fault {
        "cut" => body.truncate(last - 1),
        "half" => body.truncate(last / 2),
        "sum" => body[last - 6] ^= 1,
        "plain" => body = b"hello".to_vec(),
        "empty" => body.clear(),
        "more" => body.extend_from_slice(b"junk"),
        "twice" => body.extend_from_within(..),
        _ => {}
    }
    let encoding = if named == "none" { String::new() } else { format!("Content-Encoding: {named}\r\n") };
    write!(out, "HTTP/1.1 200 OK\r\n{encoding}X-Asked: {asked}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())?;
    if !head {
        out.write_all(&body)?;
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    println!("{}", listener.local_addr()?.port());
    for stream in listener.incoming() {
        let stream = stream?;
        std::thread::spawn(move || serve(stream));
    }
    Ok(())
}
