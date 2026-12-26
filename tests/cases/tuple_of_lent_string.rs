use std::net::ToSocketAddrs;

fn pair(p: (&str, u16)) -> usize {
    p.0.len() + p.1 as usize
}

fn split(s: &str) -> (String, u16) {
    (s.to_string(), 80)
}

fn main() {
    let (host, port) = split("example");
    let n = pair((host.as_str(), port));
    let t = (host.as_str(), port);
    println!("{n} {} {} {host}", t.0, pair(t));
    let (name, at) = split("127.0.0.1");
    let addr = (name.as_str(), at).to_socket_addrs().unwrap().next().unwrap();
    println!("{addr} {name}");
}
