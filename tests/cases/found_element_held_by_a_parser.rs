// The child a find-and-prepare method answers, lent to a parser of its own for a block and then read,
// as clap's Parser::parse_subcommand.
struct Node {
    name: String,
    uses: u32,
    children: Vec<Node>,
}

struct Walk<'a> {
    node: &'a mut Node,
    depth: u32,
}

impl<'a> Walk<'a> {
    fn new(node: &'a mut Node) -> Self {
        Walk { node, depth: 0 }
    }

    fn step(&mut self, seen: &mut Vec<String>) -> Result<(), String> {
        self.depth += 1;
        self.node.uses += self.depth;
        seen.push(self.node.name.clone());
        Ok(())
    }
}

impl Node {
    fn build(&mut self, name: &str) -> Option<&mut Self> {
        let child = match self.children.iter_mut().find(|c| c.name == name) {
            Some(child) => child,
            None => return None,
        };
        child.uses += 1;
        Some(child)
    }
}

struct Top {
    cmd: Node,
    at: u32,
}

impl Top {
    fn sub(&mut self, name: &str, seen: &mut Vec<String>, keep: bool) -> Result<(), String> {
        let lenient = self.cmd.uses > 100;
        if let Some(sc) = self.cmd.build(name) {
            let mut got = Vec::new();
            {
                let mut p = Walk::new(sc);
                if keep {
                    p.depth = self.at;
                }
                if let Err(error) = p.step(&mut got) {
                    if lenient {
                        seen.push(error);
                    } else {
                        return Err(error);
                    }
                }
            }
            seen.push(format!("{} {}", sc.name, got.len()));
        }
        Ok(())
    }
}

pub fn run() -> String {
    let child = Node { name: String::from("add"), uses: 0, children: Vec::new() };
    let mut top = Top { cmd: Node { name: String::from("app"), uses: 0, children: vec![child] }, at: 4 };
    let mut seen = Vec::new();
    let first = top.sub("add", &mut seen, true);
    let second = top.sub("rm", &mut seen, false);
    format!("{} {} {:?} {}", first.is_ok(), second.is_ok(), seen, top.cmd.children[0].uses)
}
