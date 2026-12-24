use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

struct HttpBody {
    content_length: Option<u64>,
    reader: BufReader<TcpStream>,
}

fn read_request(stream: &mut TcpStream) -> String {
    let mut buf = [0u8; 2048];
    let n = stream.read(&mut buf).unwrap_or(0);
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

fn serve(idx: usize, mut sock: TcpStream, p: &[u8]) {
    let asked = read_request(&mut sock);
    println!("request {idx}: {}", asked.starts_with("GET /"));
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", p.len());
    let _ = sock.write_all(head.as_bytes());
    let _ = sock.write_all(p);
}

fn spawn_server(p: Vec<u8>) -> (String, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let url = format!("{addr}");
    let count = Arc::new(AtomicUsize::new(0));
    let handle = std::thread::spawn(move || {
        while let Ok((sock, _)) = listener.accept() {
            let idx = count.fetch_add(1, Ordering::SeqCst);
            serve(idx, sock, &p);
            if idx >= 1 {
                break;
            }
        }
    });
    (url, handle)
}

fn open(host_port: &str) -> std::io::Result<HttpBody> {
    let mut sock = TcpStream::connect(host_port)?;
    let _ = sock.set_read_timeout(Some(Duration::from_secs(30)));
    sock.write_all(format!("GET / HTTP/1.1\r\nHost: {host_port}\r\n\r\n").as_bytes())?;
    let mut reader = BufReader::new(sock);
    let mut content_length = None;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<u64>().ok();
            }
        }
    }
    Ok(HttpBody { content_length, reader })
}

fn probe(stream: &mut UnixStream) -> Option<u32> {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
    stream.write_all(&7u32.to_ne_bytes()).ok()?;
    let mut header = [0u8; 4];
    if stream.read_exact(&mut header).is_err() {
        return None;
    }
    Some(u32::from_ne_bytes(header[0..4].try_into().ok()?))
}

fn main() {
    let payload = b"payload-0123".to_vec();
    let p = payload.clone();
    let (url, handle) = spawn_server(p);
    for _ in 0..2 {
        let mut body = open(&url).unwrap();
        let mut got = Vec::new();
        body.reader.read_to_end(&mut got).unwrap();
        println!("{:?} {}", body.content_length, got == payload);
    }
    handle.join().unwrap();

    let (mut client, mut server) = UnixStream::pair().unwrap();
    let handle = std::thread::spawn(move || {
        let mut req = [0u8; 4];
        server.read_exact(&mut req).unwrap();
        let mut msg = Vec::new();
        msg.extend_from_slice(&(u32::from_ne_bytes(req) * 6).to_ne_bytes());
        server.write_all(&msg).unwrap();
    });
    println!("{:?}", probe(&mut client));
    handle.join().unwrap();
}
