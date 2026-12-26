// A reference parameter that goes on to a child of what it named, which a method of a frame answers.
#[derive(Clone, Debug)]
enum Tree {
    Leaf(u32),
    Node(Vec<Tree>),
}

struct Frame<'a> {
    head: &'a Tree,
    left: usize,
}

impl<'a> Frame<'a> {
    fn child(&self) -> &'a Tree {
        self.head
    }
}

fn induct(t: &Tree) -> Option<Frame<'_>> {
    match t {
        Tree::Leaf(_) => None,
        Tree::Node(all) => all.last().map(|head| Frame { head, left: all.len() - 1 }),
    }
}

fn last<'a>(mut t: &'a Tree) -> (u32, usize) {
    let mut left = 0;
    loop {
        if let Some(f) = induct(t) {
            left += f.left;
            t = f.child();
            continue;
        }
        return match t {
            Tree::Leaf(n) => (*n, left),
            Tree::Node(_) => (0, left),
        };
    }
}

fn main() {
    let t = Tree::Node(vec![Tree::Leaf(1), Tree::Node(vec![Tree::Leaf(2), Tree::Leaf(3), Tree::Leaf(4)])]);
    println!("{:?} {:?}", last(&t), last(&Tree::Node(Vec::new())));
}
