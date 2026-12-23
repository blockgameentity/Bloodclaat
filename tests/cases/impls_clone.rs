//! Hand-written `Clone` that Blood's own `clone` stands for.
use std::marker::PhantomData;

struct Point {
    x: i32,
    y: i32,
}
impl Clone for Point {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for Point {}

struct Named {
    name: String,
    tags: Vec<u32>,
    mark: u8,
    _kind: PhantomData<u64>,
}
impl Clone for Named {
    fn clone(&self) -> Named {
        Named { name: self.name.clone(), tags: self.tags.clone(), mark: self.mark, _kind: PhantomData }
    }
}

struct Pair<T>(T, T);
impl<T: Clone> Clone for Pair<T> {
    fn clone(&self) -> Self {
        Pair(self.0.clone(), self.1.clone())
    }
}

enum Tree {
    Leaf,
    Value(u32),
    Node { left: Vec<Tree>, weight: u64 },
}
impl Clone for Tree {
    fn clone(&self) -> Self {
        match self {
            Tree::Leaf => Tree::Leaf,
            Tree::Value(v) => Tree::Value(*v),
            Tree::Node { left, weight } => Tree::Node { left: left.clone(), weight: *weight },
        }
    }
}

fn total(t: &Tree) -> u64 {
    match t {
        Tree::Leaf => 1,
        Tree::Value(v) => *v as u64,
        Tree::Node { left, weight } => {
            let mut sum = *weight;
            for i in 0..left.len() {
                sum += total(&left[i]);
            }
            sum
        }
    }
}

fn twice<T: Clone>(t: &T) -> (T, T) {
    (t.clone(), t.clone())
}

pub fn run() -> String {
    let p = Point { x: 1, y: 2 };
    let mut q = p.clone();
    q.x += 10;
    let a = Named { name: "a".to_string(), tags: vec![1], mark: 7, _kind: PhantomData };
    let mut b = a.clone();
    b.name.push('b');
    b.tags.push(2);
    let mut c = Pair(a.clone(), b.clone()).clone();
    c.clone_from(&Pair(b.clone(), a.clone()));
    let tree = Tree::Node { left: vec![Tree::Value(3), Tree::Leaf], weight: 100 };
    let (x, y) = twice(&tree);
    let many = vec![tree.clone(), Tree::Value(9)].clone();
    format!(
        "{} {} {} {} {} {} {} {} {} {} {} {}\n",
        p.x, p.y, q.x, a.name, b.name, a.tags.len() + b.tags.len(), b.mark, c.0.name, c.1.name, total(&x) + total(&y), total(&many[0]), total(&many[1])
    )
}
