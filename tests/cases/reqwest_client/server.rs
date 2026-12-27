//! What the case's requests go to: routes that answer with what they were sent.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

/// What the TLS servers are and show: their ports, the certificate they serve and a client's own.
struct Tls {
    open: u16,
    mutual: u16,
    cert: Vec<u8>,
    identity: Vec<u8>,
}

/// Makes a self-signed certificate that is no authority, for `127.0.0.1`.
fn certificate(dir: &Path, name: &str) -> std::io::Result<()> {
    Command::new("openssl")
        .args(["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes", "-days", "2"])
        .args(["-subj", "/CN=127.0.0.1", "-addext", "subjectAltName=IP:127.0.0.1", "-addext", "basicConstraints=critical,CA:FALSE"])
        .args(["-keyout", &format!("{name}.key"), "-out", &format!("{name}.pem")])
        .current_dir(dir)
        .stderr(Stdio::null())
        .status()?;
    Ok(())
}

/// `openssl s_server` answering with the file `page`, which holds the whole response. The shell
/// waits on a pipe that only this program holds, so both end with it, however it ends, and the files go.
fn tls_server(dir: &Path, more: &[&str]) -> std::io::Result<u16> {
    let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let mut shell = Command::new("sh")
        .args(["-c", "openssl \"$@\" < /dev/null & cat; kill $!; rm -rf \"$PWD\"", "sh"])
        .args(["s_server", "-quiet", "-HTTP", "-cert", "server.pem", "-key", "server.key", "-accept"])
        .arg(format!("127.0.0.1:{port}"))
        .args(more)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::mem::forget(shell.stdin.take());
    for _ in 0..200 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(port)
}

fn tls() -> std::io::Result<Tls> {
    let dir = std::env::temp_dir().join(format!("reqwest-case-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    certificate(&dir, "server")?;
    certificate(&dir, "client")?;
    std::fs::write(dir.join("page"), "HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\nsecret")?;
    let open = tls_server(&dir, &[])?;
    let mutual = tls_server(&dir, &["-Verify", "1", "-verify_return_error", "-CAfile", "client.pem"])?;
    let mut identity = std::fs::read(dir.join("client.key"))?;
    identity.extend(std::fs::read(dir.join("client.pem"))?);
    Ok(Tls { open, mutual, cert: std::fs::read(dir.join("server.pem"))?, identity })
}

fn serve(stream: TcpStream, tls: &Tls) -> std::io::Result<()> {

    let mut out = stream.try_clone()?;
    let mut from = BufReader::new(stream);
    loop {
        let mut line = String::new();
        if from.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let mut words = line.split_whitespace();
        let method = words.next().unwrap_or("").to_string();
        let path = words.next().unwrap_or("").to_string();
        let mut headers = Vec::new();
        let mut length = 0;
        loop {
            let mut line = String::new();
            from.read_line(&mut line)?;
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            let Some((name, value)) = line.split_once(':') else { continue };
            let name = name.to_lowercase();
            if name == "content-length" {
                length = value.trim().parse().unwrap_or(0);
            }
            if name != "host" && name != "content-length" {
                headers.push(format!("{name}={}", value.trim()));
            }
        }
        let mut body = vec![0; length];
        from.read_exact(&mut body)?;
        headers.sort();
        let echo = format!("{method} {path} [{}] {:?}", headers.join(", "), String::from_utf8_lossy(&body));
        let (status, extra, answer) = match path.as_str() {
            "/tls-port" => ("200 OK", String::new(), tls.open.to_string().into_bytes()),
            "/mutual-port" => ("200 OK", String::new(), tls.mutual.to_string().into_bytes()),
            "/cert" => ("200 OK", String::new(), tls.cert.clone()),
            "/identity" => ("200 OK", String::new(), tls.identity.clone()),
            "/missing" => ("404 Not Found", String::new(), b"nothing here".to_vec()),
            "/broken" => ("503 Service Unavailable", String::new(), Vec::new()),
            "/see-other" => ("303 See Other", "Location: /echo\r\n".into(), Vec::new()),
            "/moved" => ("307 Temporary Redirect", "Location: /echo\r\n".into(), Vec::new()),
            "/loop" => ("302 Found", "Location: /loop\r\n".into(), Vec::new()),
            "/latin" => ("200 OK", String::new(), vec![b'a', 0xff, b'b']),
            "/slow" => {
                std::thread::sleep(Duration::from_secs(2));
                ("200 OK", String::new(), b"late".to_vec())
            }
            _ => ("200 OK", String::new(), echo.into_bytes()),
        };
        write!(out, "HTTP/1.1 {status}\r\n{extra}Content-Length: {}\r\n\r\n", answer.len())?;
        if method != "HEAD" {
            out.write_all(&answer)?;
        }
    }
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let tls = Arc::new(tls()?);
    println!("{}", listener.local_addr()?.port());
    for stream in listener.incoming() {
        let stream = stream?;
        let tls = tls.clone();
        std::thread::spawn(move || serve(stream, &tls));
    }
    Ok(())
}
