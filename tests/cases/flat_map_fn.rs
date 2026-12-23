enum Tree { Leaf(u32), Node(Vec<Tree>) }

impl Tree {
    fn leaves(&self) -> Vec<u32> {
        match self {
            Tree::Leaf(x) => vec![*x],
            Tree::Node(args) => args.iter().flat_map(Tree::leaves).collect(),
        }
    }
}

pub fn run() -> String {
    let t = Tree::Node(vec![Tree::Leaf(1), Tree::Node(vec![Tree::Leaf(2), Tree::Leaf(3)])]);
    let all = vec![t, Tree::Leaf(4)];
    let v: Vec<u32> = all.iter().flat_map(Tree::leaves).collect();
    format!("{v:?} {}", all.iter().flat_map(Tree::leaves).count())
}
