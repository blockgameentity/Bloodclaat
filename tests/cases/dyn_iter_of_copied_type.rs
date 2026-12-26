// A boxed iterator over borrows of a generic type that holds itself, as addr2line's walk over its units and
// their ranges: the type is copied for its argument, and the iterator's own type is named after that copy.

//@ gap: a boxed iterator that hands out pairs of borrowed items

enum Tree<T> {
    Leaf(T),
    Node(Vec<Tree<T>>),
}

impl<T: Copy + Into<u64>> Tree<T> {
    fn sum(&self) -> u64 {
        match self {
            Tree::Leaf(value) => (*value).into(),
            Tree::Node(kids) => kids.iter().map(|kid| kid.sum()).sum(),
        }
    }
}

struct Walk<'a> {
    pairs: Box<dyn Iterator<Item = (&'a Tree<u32>, &'a u64)> + 'a>,
    seen: usize,
}

impl<'a> Walk<'a> {
    fn new(trees: &'a [Tree<u32>], weights: &'a [u64]) -> Self {
        Walk { pairs: Box::new(weights.iter().enumerate().map(move |(at, weight)| (&trees[at], weight))), seen: 0 }
    }

    fn step(&mut self) -> Option<u64> {
        let (tree, weight) = self.pairs.next()?;
        self.seen += 1;
        Some(tree.sum() * *weight)
    }
}

fn main() {
    let trees = vec![Tree::Leaf(3), Tree::Node(vec![Tree::Leaf(4), Tree::Node(vec![Tree::Leaf(5)])]), Tree::Node(vec![])];
    let weights = [10, 100, 1000];
    let mut walk = Walk::new(&trees, &weights);
    while let Some(total) = walk.step() {
        println!("{total}");
    }
    println!("{}", walk.seen);
}
