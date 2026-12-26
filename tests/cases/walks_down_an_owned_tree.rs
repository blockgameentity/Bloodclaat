// A `&mut` that is moved down a tree, a call answering each part, over a local that nothing names after;
// the calls change the part, and the way down may stop at a part that is not there.
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Node {
    name: String,
    full: Option<String>,
    built: u32,
    parts: Vec<Node>,
    mark: Arc<Mutex<u32>>,
}

impl Node {
    fn find(&self, name: &str) -> Option<&Node> {
        self.parts.iter().find(|p| p.name == name)
    }

    fn build(&mut self, name: &str) -> Option<&mut Self> {
        let mut full = self.full.clone().unwrap_or_default();
        let part = match self.parts.iter_mut().find(|p| p.name == name) {
            Some(part) => part,
            None => return None,
        };
        full.push('/');
        full.push_str(&part.name);
        part.full = Some(full);
        part.built += 1;
        Some(part)
    }
}

fn node(name: &str, parts: Vec<Node>) -> Node {
    Node { name: name.to_string(), full: None, built: 0, parts, mark: Arc::new(Mutex::new(7)) }
}

struct Shown<'a> {
    node: &'a mut Node,
}

impl<'a> Shown<'a> {
    fn new(node: &'a mut Node) -> Self {
        Shown { node }
    }

    fn text(&self) -> String {
        format!("{} {:?} {} {}", self.node.name, self.node.full, self.node.built, self.node.parts.len())
    }
}

fn walk<'a>(tree: &Node, names: impl Iterator<Item = &'a str>) -> Result<String, String> {
    let mut node = tree.clone();
    let at = {
        let mut at = &mut node;

        for name in names {
            at = if let Some(found) = at.find(name).map(|p| p.name.to_owned()) {
                at.build(&found).unwrap()
            } else {
                return Err(format!("no {name} in {:?}, built {}", at.full, at.built));
            };
        }

        at
    };
    at.built += 10;
    let marks = Arc::strong_count(&at.mark);
    if marks > 2 {
        return Err(format!("{marks} marks"));
    }
    let shown = Shown::new(at);
    Ok(shown.text())
}

fn deepest(tree: &Node, names: &[&str]) -> String {
    let mut node = tree.clone();
    let mut at = &mut node;
    for name in names {
        at = at.build(name).expect("a part of that name");
        at.name.push('!');
    }
    format!("{} {}", at.name, at.parts.len())
}

pub fn run() -> String {
    let tree = node("root", vec![node("a", vec![node("b", vec![]), node("c", vec![node("d", vec![])])]), node("e", vec![])]);
    let mut out = String::new();
    for way in [&["e"][..0], &["e"], &["a", "c"], &["a", "c", "d"], &["a", "x"], &["y"]] {
        out.push_str(&format!("{:?}\n", walk(&tree, way.iter().copied())));
    }
    out.push_str(&deepest(&tree, &["a", "c"]));
    out.push_str(&format!(" {} {:?}", tree.built, tree.parts[0].full));
    let counts = [&tree, &tree.parts[0], &tree.parts[0].parts[1]].map(|n| Arc::strong_count(&n.mark));
    out.push_str(&format!(" {counts:?}"));
    out
}
