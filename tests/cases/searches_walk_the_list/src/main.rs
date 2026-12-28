//@ file-has: main.blood for 
//@ file-lacks: main.blood  in 0..
//@ file-lacks: main.blood loop {
//@ file-has: main.blood .get_text(
// What a search over a list answers is lent by `for` itself, and `next`, `nth` and `last` of a list are one call: each
// closure still runs in order and stops where Rust stops, and the list is made once.
use std::cell::RefCell;
#[derive(Debug)]
struct Node { name: String, rank: usize }
struct Fleet { nodes: Vec<Node>, aliases: Vec<String>, log: RefCell<Vec<String>> }
impl Fleet {
    fn note(&self, what: &str) { self.log.borrow_mut().push(what.to_string()); }
    fn find(&self, name: &str) -> Option<&Node> { self.nodes.iter().find(|n| { self.note(&n.name); n.name == name }) }
    fn last_low(&self) -> Option<&Node> { self.nodes.iter().filter(|n| n.rank < 3).last() }
    fn highest(&self) -> Option<&Node> { self.nodes.iter().max_by_key(|n| { self.note(&n.name); n.rank }) }
    fn lowest(&self) -> Option<&Node> { self.nodes.iter().min_by_key(|n| n.rank) }
    fn by_name(&self) -> Option<&Node> { self.nodes.iter().min_by(|a, b| b.name.cmp(&a.name)) }
    fn alias(&self, start: &str) -> Option<&String> { self.aliases.iter().find(|a| a.starts_with(start)) }
    fn second(&self) -> Option<&Node> { self.nodes.iter().nth(1) }
    fn first(&self) -> Option<&Node> { self.nodes.iter().next() }
    fn end(&self) -> Option<&Node> { self.nodes.iter().last() }
    fn text(&self, log: &str) -> String { self.note(log); "GET /path HTTP/1.1".to_string() }
    fn place(&self, n: usize) -> usize { self.note("place"); n }
}
fn address(host: &str) -> Option<std::net::SocketAddr> { std::net::ToSocketAddrs::to_socket_addrs(&(host, 80)).ok()?.next() }
fn picked<'a>(list: &[&'a Node], rank: usize) -> Option<&'a Node> { list.iter().find(|n| n.rank == rank).copied() }
fn target(head: &str) -> Option<&str> { head.split_whitespace().nth(1) }
fn code(line: &str) -> u16 { line.split(' ').nth(1).and_then(|c| c.parse().ok()).unwrap_or(0) }

fn main() {
    let node = |name: &str, rank| Node { name: name.to_string(), rank };
    let f = Fleet { nodes: vec![node("a", 2), node("b", 5), node("c", 1), node("d", 5), node("e", 1)], aliases: vec!["one".into(), "two".into()], log: RefCell::new(vec![]) };
    println!("{:?} {:?}", f.find("c"), f.find("x").is_none());
    println!("{:?} {:?} {:?}", f.last_low(), f.highest(), f.lowest());
    println!("{:?} {:?} {:?}", f.by_name(), f.alias("tw"), f.alias("z"));
    println!("{:?} {:?} {:?}", f.first(), f.second(), f.end());
    println!("{:?}", f.text("made").split(' ').nth(f.place(2)));
    println!("{:?}", f.text("made again").split(' ').nth(f.place(9)));
    println!("{}", f.log.borrow().join(","));
    let some: Vec<&Node> = f.nodes.iter().filter(|n| n.rank > 1).collect();
    println!("{:?} {:?}", picked(&some, 5), picked(&some, 1));
    println!("{:?} {:?} {}", target("GET  /a b"), target("GET"), code("HTTP/1.1 204 No"));
    let host = "box.lan.example";
    println!("{} {:?} {:?}", host.split('.').next().unwrap_or(host), host.split('.').last(), "".split('.').next());
    println!("{:?}", host.split('.').find(|p| p.len() == 3 && *p != "box"));
    println!("{:?} {:?}", address("127.0.0.1"), address("::1"));
    let none = Fleet { nodes: vec![], aliases: vec![], log: RefCell::new(vec![]) };
    println!("{:?} {:?} {:?} {:?}", none.first(), none.end(), none.highest(), none.alias(""));
    let bytes = [3u8, 9, 4];
    println!("{:?} {:?} {:?} {:?}", bytes.iter().next(), bytes.iter().nth(2), bytes.iter().last(), bytes.iter().find(|b| **b > 3));
}
