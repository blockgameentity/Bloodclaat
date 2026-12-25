// A slice answered as one value (`slice::from_ref`), as the whole of a list or as nothing, as
// regex's `HirKind::subs`: Blood views no single value and no empty list, so each answer is a list
// of its own.
enum Kind {
    Empty,
    Group(Box<Node>),
    Concat(Vec<Node>),
}

struct Node {
    name: String,
    kind: Kind,
}

impl Kind {
    fn subs(&self) -> &[Node] {
        match *self {
            Kind::Empty => &[],
            Kind::Group(ref sub) => core::slice::from_ref(sub),
            Kind::Concat(ref subs) => subs,
        }
    }
}

fn walk(n: &Node, out: &mut String) {
    out.push_str(&n.name);
    if !n.kind.subs().is_empty() {
        out.push('(');
        for s in n.kind.subs() {
            walk(s, out);
        }
        out.push(')');
    }
}

fn leaf(name: &str) -> Node {
    Node { name: name.to_string(), kind: Kind::Empty }
}

fn main() {
    let concat = Node { name: "c".to_string(), kind: Kind::Concat(vec![leaf("x"), leaf("y")]) };
    let tree = Node { name: "g".to_string(), kind: Kind::Group(Box::new(concat)) };
    let mut out = String::new();
    walk(&tree, &mut out);
    println!("{out} {} {}", tree.kind.subs().len(), tree.kind.subs()[0].name);
}
