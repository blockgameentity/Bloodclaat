// Writing through `entry(k).or_*` of a map that a `match` or `if let` binds out of a `&mut` enum,
// as serde_json's `v["k"] = x` does: the write has to be in the original afterwards.
use std::collections::{BTreeMap, HashMap};

#[derive(Debug)]
pub enum Node {
    Null,
    Number(u64),
    Object(BTreeMap<String, Node>),
    Seen(HashMap<u64, u64>),
}

fn index_or_insert<'v>(k: &str, v: &'v mut Node) -> &'v mut Node {
    if let Node::Null = v {
        *v = Node::Object(BTreeMap::new());
    }
    match v {
        Node::Object(map) => map.entry(k.to_owned()).or_insert(Node::Null),
        _ => panic!("cannot access key {:?}", k),
    }
}

fn say(n: u64, log: &mut Vec<u64>) -> u64 {
    log.push(n);
    n
}

// Rust works out the right side first, then the key and what `or_insert` is given.
fn put(v: &mut Node, log: &mut Vec<u64>) {
    match v {
        Node::Object(map) => *map.entry(say(2, log).to_string()).or_insert(Node::Number(say(3, log))) = Node::Number(say(1, log)),
        Node::Seen(map) => *map.entry(say(4, log)).or_default() += say(5, log),
        _ => {}
    }
}

fn count(v: &mut Node, k: &str) {
    if let Node::Object(map) = v {
        *map.entry(k.to_owned()).or_insert(Node::Number(0)) = Node::Number(map.len() as u64);
    }
}

fn main() {
    let mut n = Node::Null;
    *index_or_insert("a", &mut n) = Node::Number(1);
    *index_or_insert("a", &mut n) = Node::Number(2);
    *index_or_insert("b", &mut n) = Node::Null;
    let mut log = Vec::new();
    put(&mut n, &mut log);
    put(&mut n, &mut log);
    count(&mut n, "a");
    count(&mut n, "z");
    println!("{n:?} {log:?}");
    let mut seen = Node::Seen(HashMap::new());
    put(&mut seen, &mut log);
    put(&mut seen, &mut log);
    println!("{seen:?} {log:?}");
}
