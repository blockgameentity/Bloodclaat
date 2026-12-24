use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::time::Duration;

fn send<W: Write>(w: &mut W, text: &str) -> std::io::Result<()> {
    w.write_all(text.as_bytes())?;
    w.flush()
}

fn pair() -> std::io::Result<()> {
    let (mut a, mut b) = UnixStream::pair()?;
    println!("{a:?} {}", b.as_raw_fd() > 2);
    send(&mut a, "hello")?;
    write!(a, " {}\n", 7)?;
    let mut five = [0u8; 5];
    b.read_exact(&mut five)?;
    println!("{:?}", std::str::from_utf8(&five));
    b.set_read_timeout(Some(Duration::from_millis(20)))?;
    let mut rest = [0u8; 64];
    let n = b.read(&mut rest)?;
    println!("{n}");
    let e = b.read(&mut rest).unwrap_err();
    println!("{} {e}", e.kind() == ErrorKind::WouldBlock);
    println!("{}", b.set_read_timeout(Some(Duration::ZERO)).unwrap_err());
    b.set_read_timeout(None)?;
    b.set_nonblocking(true)?;
    println!("{}", b.read(&mut rest).is_err());
    b.set_nonblocking(false)?;
    let mut again = a.try_clone()?;
    send(&mut again, "one\ntwo\n")?;
    a.shutdown(Shutdown::Write)?;
    let mut lines = BufReader::new(b);
    let mut line = String::new();
    while lines.read_line(&mut line)? > 0 {
        print!("{line}");
        line.clear();
    }
    println!("{}", send(&mut again, "late").unwrap_err());
    let fd: OwnedFd = again.into();
    let mut back = UnixStream::from(fd);
    println!("{}", back.write(b"x").is_err());
    Ok(())
}

fn named() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("bc-sock-{}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    println!("{}", UnixStream::connect(&path).unwrap_err());
    let listener = UnixListener::bind(&path)?;
    let mut client = UnixStream::connect(&path)?;
    let (mut server, _) = listener.accept()?;
    client.write_all(b"ping")?;
    drop(client);
    let mut got = String::new();
    server.read_to_string(&mut got)?;
    println!("{got}");
    println!("{}", UnixListener::bind(&path).is_err());
    std::fs::remove_file(&path)?;
    Ok(())
}

fn main() {
    if let Err(e) = pair() {
        println!("pair: {e}");
    }
    if let Err(e) = named() {
        println!("named: {e}");
    }
}
