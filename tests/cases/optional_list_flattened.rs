// `flatten` over an `Option` of a borrowed list, one within the other, and a line read into a text thrown away.
use std::collections::HashSet;

struct Node {
    kids: Option<Vec<Node>>,
    name: Option<String>,
}

impl Node {
    fn list(&self) -> Option<&Vec<Node>> {
        self.kids.as_ref()
    }
}

fn names(root: &Node) -> HashSet<String> {
    let mut ids = HashSet::new();
    for source in root.list().into_iter().flatten() {
        for p in source.list().into_iter().flatten() {
            if let Some(id) = p.name.as_deref() {
                ids.insert(id.to_lowercase());
            }
        }
    }
    ids
}

fn first_long(root: &Node, least: usize) -> Option<String> {
    root.list().into_iter().flatten().filter_map(|n| n.name.clone()).find(|n| n.len() >= least)
}

fn prompt(ok: bool) -> bool {
    if !ok {
        let _ = std::io::stdin().read_line(&mut String::new());
    }
    ok
}

fn leaf(name: &str) -> Node {
    Node { kids: None, name: Some(name.to_string()) }
}

fn main() {
    let tree = Node { kids: Some(vec![Node { kids: Some(vec![leaf("X"), leaf("Y")]), name: None }, leaf("Zed"), leaf("Zero")]), name: None };
    let mut all: Vec<_> = names(&tree).into_iter().collect();
    all.sort();
    println!("{all:?} {:?} {:?}", first_long(&tree, 3), first_long(&tree, 9));
    println!("{}", names(&leaf("a")).len());
    println!("{} {}", prompt(true), prompt(false));
}
