// A `&mut self` method that finds a child, prepares it and answers it in an `Option`, as clap's
// Command::_build_subcommand: what the caller does with the answer is done to the child kept.
struct Node {
    name: String,
    path: String,
    uses: u32,
    children: Vec<Node>,
}

macro_rules! some {
    ($e:expr) => {
        match $e {
            Some(v) => v,
            None => return None,
        }
    };
}

impl Node {
    fn new(name: &str) -> Node {
        Node { name: name.to_string(), path: String::new(), uses: 0, children: Vec::new() }
    }

    fn build(&mut self, name: &str) -> Option<&mut Self> {
        let prefix = self.name.clone();
        let child = some!(self.children.iter_mut().find(|c| c.name == name));
        child.path = format!("{prefix} {}", child.name);
        self.uses += 1;
        child.uses += 1;
        Some(child)
    }

    fn visit(&mut self, name: &str) -> bool {
        if let Some(child) = self.build(name) {
            child.uses += 10;
            child.children.push(Node::new("leaf"));
            return true;
        }
        false
    }
}

pub fn run() -> String {
    let mut root = Node::new("root");
    root.children.push(Node::new("add"));
    root.children.push(Node::new("rm"));
    let found = root.visit("rm");
    let missing = root.visit("mv");
    let deeper = match root.build("rm") {
        Some(rm) => rm.visit("leaf"),
        None => false,
    };
    let mut out = format!("{found} {missing} {deeper} {}", root.uses);
    for child in &root.children {
        out.push_str(&format!(" [{} {} {} {}]", child.name, child.path, child.uses, child.children.len()));
    }
    out
}
