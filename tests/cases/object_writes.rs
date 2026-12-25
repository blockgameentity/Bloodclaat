// Many writes through `ref mut` into one object, as `v["k"] = x` in a loop. The count is read, so
// `tests/work` can ask for more: the map is moved out of the enum and back, never copied.
use std::collections::BTreeMap;

pub enum Node {
    Null,
    Number(u64),
    Object(BTreeMap<String, Node>),
    List(Vec<u64>),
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

fn push(v: &mut Node, x: u64) {
    if let Node::List(items) = v {
        items.push(x);
    }
}

fn main() {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap();
    let count: u64 = line.trim().parse().unwrap();
    let mut object = Node::Null;
    let mut list = Node::List(Vec::new());
    for i in 0..count {
        *index_or_insert(&format!("k{i}"), &mut object) = Node::Number(i);
        push(&mut list, i);
    }
    let mut sum = 0;
    if let Node::Object(map) = &object {
        for v in map.values() {
            if let Node::Number(n) = v {
                sum += n;
            }
        }
        println!("{} {sum}", map.len());
    }
    if let Node::List(items) = &list {
        println!("{} {:?}", items.len(), items.last());
    }
}
