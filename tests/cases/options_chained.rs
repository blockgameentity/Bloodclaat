// `filter`, `map` and `and_then` of an `Option` as methods with closures, on what is lent, copied and owned, one behind the other,
// and those that must not be: a closure that counts, one that gives a value away, one that lends what it was given, one of steps.
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
struct Node {
    ssh: String,
    port: Option<u16>,
    up: Option<String>,
}

struct Net {
    me: String,
    hub: String,
    nodes: BTreeMap<String, Node>,
}

impl Net {
    fn me_node(&self) -> Option<&Node> {
        self.nodes.get(&self.me)
    }
    fn node(&self, name: &str) -> Option<&Node> {
        self.nodes.get(name)
    }
}

fn host(node: &Node) -> &str {
    &node.ssh
}

fn port(node: &Node) -> Option<u16> {
    node.port
}

fn longer(text: String) -> Option<String> {
    if text.len() > 2 { Some(text + "!") } else { None }
}

fn ping(net: &Net, name: &str) -> Option<String> {
    net.me_node()
        .filter(|_| name != net.me)
        .map(|n| host(n).to_owned())
        .or_else(|| (name != net.hub).then(|| "the hub".to_owned()))
}

fn lent<'a>(net: &'a Net, name: &str) -> Option<&'a str> {
    net.node(name).filter(|n| n.ssh != "two").map(host)
}

fn port_of(net: &Net, name: &str) -> Option<u16> {
    net.node(name).and_then(port).filter(|p| *p > 22)
}

fn above<'a>(net: &'a Net, name: &str) -> Option<&'a Node> {
    net.node(name).and_then(|n| n.up.as_deref()).and_then(|up| net.node(up))
}

fn owned(text: Option<String>, not: &str) -> Option<String> {
    text.filter(|t| t != not).and_then(longer)
}

fn counted(count: &Cell<u32>, n: Option<u32>) -> Option<u32> {
    n.filter(|n| {
        count.set(count.get() + 1);
        *n % 2 == 1
    })
    .map(|n| {
        count.set(count.get() + 10);
        n + count.get()
    })
}

fn changed(n: Option<u32>) -> (Option<u32>, u32) {
    let mut seen = 0;
    let out = n.filter(|n| {
        seen += n;
        seen > 3
    });
    (out, seen)
}

fn given(text: Option<u8>, mut kept: Vec<u8>) -> Option<Vec<u8>> {
    text.map(|t| {
        kept.push(t);
        kept
    })
}

fn asked(net: &Net, name: &str) -> &'static str {
    if net.node(name).filter(|n| n.port.is_some()).is_some() {
        return "with a port";
    }
    if let Some(n) = net.node(name).filter(|n| n.up.is_some()) {
        return if n.ssh.is_empty() { "nameless" } else { "below another" };
    }
    match net.node(name).map(|n| n.ssh.clone()).filter(|s| s.len() == 3) {
        Some(s) if s == "two" => "two",
        Some(_) => "three letters",
        None => "none",
    }
}

// What is lent is copied whole by the closure, bare or in a `Cow`: the answer is a value, not lent on.
fn whole(net: &Net, name: &str) -> (Option<Node>, String) {
    let copied = net.nodes.get(name).map(|n| n.clone());
    let either = net.nodes.get(name).map(Cow::Borrowed).unwrap_or_else(|| Cow::Owned(Node { ssh: "made".to_owned(), port: None, up: None }));
    let kept = net.nodes.get(name).filter(|n| n.port.is_some()).and_then(|n| Some(n.clone()));
    (kept.or(copied), either.ssh.clone())
}

fn main() {
    let node = |ssh: &str, port, up: Option<&str>| Node { ssh: ssh.to_owned(), port, up: up.map(str::to_owned) };
    let nodes = BTreeMap::from([
        ("a".to_owned(), node("one", Some(22), None)),
        ("b".to_owned(), node("two", Some(2222), Some("a"))),
        ("c".to_owned(), node("six", None, Some("b"))),
        ("d".to_owned(), node("two", None, None)),
        ("e".to_owned(), node("five", None, None)),
    ]);
    let mut net = Net { me: "a".to_owned(), hub: "b".to_owned(), nodes };
    for name in ["a", "b", "c", "d", "e", "f"] {
        println!("{name}: {:?} {:?} {:?} {:?} {}", ping(&net, name), lent(&net, name), port_of(&net, name), above(&net, name), asked(&net, name));
    }
    println!("{:?} {:?}", whole(&net, "b"), whole(&net, "f"));
    net.me = "nobody".to_owned();
    println!("{:?} {:?}", ping(&net, "b"), ping(&net, "c"));
    for text in [None, Some("ab"), Some("abc"), Some("not")] {
        println!("{:?}", owned(text.map(str::to_owned), "not"));
    }
    let count = Cell::new(0);
    for n in [None, Some(1), Some(2), Some(5)] {
        println!("{:?} {:?} {}", counted(&count, n), changed(n), count.get());
    }
    println!("{:?} {:?}", given(Some(3), vec![1]), given(None, vec![1]));
}
