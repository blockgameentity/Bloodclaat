//! A `Drop` that only unnests its own value is not run, so it stands in nothing's way. One that
//! can be seen still runs where Rust runs it.
enum Tree {
    Leaf(u32),
    Node(Nest),
}

struct Nest {
    kids: Vec<Tree>,
}

impl Drop for Nest {
    fn drop(&mut self) {
        let mut stack = std::mem::take(&mut self.kids);
        while let Some(t) = stack.pop() {
            if let Tree::Node(mut n) = t {
                stack.append(&mut n.kids);
            }
        }
    }
}

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn count(t: Tree) -> u32 {
    match t {
        Tree::Leaf(n) => n,
        Tree::Node(n) => {
            let mut sum = 0;
            for k in &n.kids {
                if let Tree::Leaf(v) = k {
                    sum += v;
                }
            }
            sum
        }
    }
}

fn make(n: u32) -> Tree {
    Tree::Node(Nest { kids: vec![Tree::Leaf(n), Tree::Leaf(n + 1)] })
}

pub fn run() -> String {
    let a = count(make(1));
    let b = count(make(5));
    let l = Loud(7);
    println!("before {}", l.0);
    drop(l);
    println!("after");
    format!("{a} {b}\n")
}
