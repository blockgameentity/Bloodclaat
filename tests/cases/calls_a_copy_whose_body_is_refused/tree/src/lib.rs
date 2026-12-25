// A generic function refused for what its body does stays callable: only the path that reaches it
// stops, as clap's parser, which calls parse_help_subcommand only for `help`.
pub struct Node {
    pub children: Vec<Node>,
    pub seen: u32,
}

impl Node {
    fn child(&mut self) -> Option<&mut Node> {
        self.children.first_mut()
    }
}

pub fn walk(node: &Node, names: impl Iterator<Item = String>) -> u32 {
    let mut copy = Node { children: Vec::new(), seen: node.seen };
    let mut at = &mut copy;
    for name in names {
        at.seen += name.len() as u32;
        at = if at.children.is_empty() { at } else { at.child().unwrap() };
    }
    at.seen
}

