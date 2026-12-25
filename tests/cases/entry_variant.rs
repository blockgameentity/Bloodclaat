//@ gap-beside: `ref mut` binding into an enum
//@ gap-beside: a `&mut` kept as a value, which would be a copy
use std::collections::{BTreeMap, HashMap};

enum Node {
    Leaf(u64),
    List(Vec<u64>),
}

impl Node {
    fn as_list_mut(&mut self) -> Option<&mut Vec<u64>> {
        match self {
            Node::List(v) => Some(v),
            _ => None,
        }
    }
}

fn show(n: &Node) -> String {
    match n {
        Node::Leaf(x) => format!("leaf {x}"),
        Node::List(v) => format!("list {v:?}"),
    }
}

fn main() {
    let mut tree: BTreeMap<String, Node> = BTreeMap::new();
    tree.insert("old".to_string(), Node::Leaf(7));
    for i in 0..5u64 {
        let key = if i % 2 == 0 { "a" } else { "old" };
        if let Node::List(v) = tree.entry(key.to_string()).or_insert(Node::List(Vec::new())) {
            v.push(i);
        } else {
            println!("{key} is no list");
        }
        if let Some(v) = tree.entry("b".to_string()).or_insert_with(|| Node::List(vec![100])).as_list_mut() {
            v.push(i);
        }
    }
    if let Node::Leaf(x) = tree.entry("n".to_string()).or_insert(Node::Leaf(1)) {
        *x += 40;
    }
    for (k, v) in &tree {
        println!("{k}: {}", show(v));
    }

    let mut hashed: HashMap<u32, Node> = HashMap::new();
    for i in 0..4u32 {
        if let Node::List(v) = hashed.entry(i % 2).or_insert(Node::List(Vec::new())) {
            v.push(u64::from(i));
        }
    }
    println!("{} {}", show(&hashed[&0]), show(&hashed[&1]));
}
