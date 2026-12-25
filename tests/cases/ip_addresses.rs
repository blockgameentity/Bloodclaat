//! Internet addresses: made, read from text, printed, asked about, compared, and taken from and
//! given to a socket's address.
use std::collections::{BTreeSet, HashMap};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

fn kind(ip: &IpAddr) -> &'static str {
    match ip {
        IpAddr::V4(v) if v.is_private() => "private",
        IpAddr::V4(_) => "four",
        IpAddr::V6(_) => "six",
    }
}

fn main() {
    let a = Ipv4Addr::new(192, 168, 1, 2);
    println!("{a} {a:?} [{a:>15}] {:?}", a.octets());
    println!("{} {} {}", a.is_private(), a.is_loopback(), Ipv4Addr::LOCALHOST.is_loopback());
    println!("{} {} {}", Ipv4Addr::UNSPECIFIED, Ipv4Addr::BROADCAST.is_broadcast(), u32::from(a));
    println!("{} {}", Ipv4Addr::from(0x0a00_0001u32), Ipv4Addr::from([8, 8, 4, 4]));
    let six = [
        Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0),
        Ipv6Addr::LOCALHOST,
        Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 1, 0, 0, 1),
        Ipv6Addr::new(1, 0, 2, 3, 4, 5, 6, 7),
        Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 0xabcd),
        a.to_ipv6_mapped(),
    ];
    for s in &six {
        println!("{s} {} {} {:?}", s.is_loopback(), s.is_unspecified(), s.segments());
    }
    println!("{:?}", six[5].to_ipv4_mapped());
    println!("{:?}", Ipv6Addr::from(six[2].octets()));
    let texts = ["1.2.3.4", "0.0.0.0", "01.2.3.4", "1.2.3", "1.2.3.256", "::", "::1", "::1::", "1:2:3:4:5:6:7:8",
        "1:2:3:4:5:6:7", "1::8", "::ffff:10.0.0.1", "fe80::1%1", "[::1]", "1.2.3.4:5", "ABCD::", "12345::", ""];
    for t in texts {
        match t.parse::<IpAddr>() {
            Ok(ip) => println!("{t:?} -> {ip} {}", kind(&ip)),
            Err(e) => println!("{t:?} -> {e} {e:?}"),
        }
    }
    println!("{:?}", "300.1.1.1".parse::<Ipv4Addr>());
    let ips = [IpAddr::V6(six[1]), IpAddr::V4(a), IpAddr::from([10, 1, 1, 1]), IpAddr::V4(a)];
    let ordered: BTreeSet<IpAddr> = ips.iter().copied().collect();
    println!("{ordered:?}");
    let mut seen = HashMap::new();
    for ip in ips {
        *seen.entry(ip).or_insert(0) += 1;
    }
    println!("{} {}", seen[&IpAddr::V4(a)], ips[1] == ips[3]);
    let at = SocketAddr::new(IpAddr::V4(a), 80);
    let other = SocketAddr::new(IpAddr::V6(six[2]), 443);
    println!("{at} {other} {} {}", at.ip(), other.ip());
    println!("{} {} {}", at.is_ipv4(), other.ip().is_ipv6(), other.port());
    println!("{}", ips[0].to_string() + &a.to_string());
}
