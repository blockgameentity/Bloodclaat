use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

fn wake(to: &str, port: u16, packet: &[u8]) -> std::io::Result<usize> {
    let sock = UdpSocket::bind("0.0.0.0:0")?;
    sock.set_broadcast(true)?;
    sock.send_to(packet, (to, port))
}

fn main() {
    let here = UdpSocket::bind("127.0.0.1:0").unwrap();
    let at: SocketAddr = here.local_addr().unwrap();
    let port = at.port();
    let packet = vec![0xffu8; 102];
    println!("{}", wake("127.0.0.1", port, &packet).unwrap());
    let mut into = [0u8; 200];
    let (n, _) = here.recv_from(&mut into).unwrap();
    println!("{n} {} {}", into[0], into[n]);

    let there = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
    println!("{}", there.send_to(b"first", at).unwrap());
    let (n, from) = here.recv_from(&mut into).unwrap();
    println!("{} {}", std::str::from_utf8(&into[..n]).unwrap(), from.port() == there.local_addr().unwrap().port());
    println!("{}", there.send_to(b"second", &format!("127.0.0.1:{port}")).unwrap());
    let n = here.recv(&mut into).unwrap();
    println!("{:?}", &into[..n]);

    there.connect(("127.0.0.1", port)).unwrap();
    println!("{}", there.send(b"third").unwrap());
    println!("{}", here.recv(&mut into).unwrap());

    here.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
    match here.recv(&mut into) {
        Ok(n) => println!("read {n}"),
        Err(e) => println!("{:?} {e}", e.kind()),
    }
    println!("{}", UdpSocket::bind("127.0.0.1").unwrap_err());
    match there.send_to(b"", "127.0.0.1:nine") {
        Ok(n) => println!("sent {n}"),
        Err(e) => println!("{e}"),
    }
}
