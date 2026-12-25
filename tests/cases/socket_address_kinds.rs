//! A socket's address read from text, made of an address and a port, changed, and in its two
//! kinds of one version.
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6};

fn main() {
    let texts = ["1.2.3.4:80", "[::1]:80", "[fe80::1%3]:65535", "[2001:db8::1%0]:007", "::1:80", "[1.2.3.4]:80", "1.2.3.4",
        "1.2.3.4:", "1.2.3.4:65536", "[::1%eth0]:80", "[::1]", "01.2.3.4:80", "localhost:80", "[::1]:80 "];
    for t in texts {
        match t.parse::<SocketAddr>() {
            Ok(a) => println!("{t:?} -> {a} {a:?} {} {} {}", a.ip(), a.port(), a.is_ipv6()),
            Err(e) => println!("{t:?} -> {e} {e:?}"),
        }
    }
    println!("{:?} {:?}", "x".parse::<SocketAddrV4>(), "1.2.3.4:5".parse::<SocketAddrV6>());
    let mut a: SocketAddr = "[fe80::1%3]:80".parse().unwrap();
    a.set_port(81);
    println!("{a} {}", a.port());
    a.set_ip(IpAddr::V6(Ipv6Addr::LOCALHOST));
    println!("{a}");
    a.set_ip(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)));
    println!("{a} {}", a == "10.0.0.1:81".parse::<SocketAddr>().unwrap());
    let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let made = [
        SocketAddr::from((ip, 1)),
        SocketAddr::from(([127, 0, 0, 1], 2)),
        SocketAddr::from((Ipv4Addr::BROADCAST, 3)),
        SocketAddr::from((Ipv6Addr::LOCALHOST, 4)),
    ];
    for m in &made {
        println!("{m}");
    }
    let mut four = SocketAddrV4::new(Ipv4Addr::new(192, 168, 0, 1), 8080);
    println!("[{four:>20}] {four:?} {} {}", four.ip(), four.port());
    four.set_port(9);
    let six = SocketAddrV6::new(Ipv6Addr::LOCALHOST, 5, 0, 7);
    println!("{six} {} {} {} {}", six.ip(), six.port(), six.flowinfo(), six.scope_id());
    println!("{} {}", SocketAddr::from(four), SocketAddr::from(six));
    println!("{} {}", four.to_string(), four < SocketAddrV4::new(Ipv4Addr::BROADCAST, 0));
}
