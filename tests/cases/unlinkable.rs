// A type without parameters may hold itself, also through a generic one.

struct Hold<T> {
    all: Vec<T>,
}

struct Node {
    value: u32,
    kids: Hold<Node>,
}

fn total(n: &Node) -> u32 {
    n.value + n.kids.all.iter().map(total).sum::<u32>()
}

enum List {
    Nil,
    Cons(u32, Box<List>),
}

fn length(l: &List) -> u32 {
    match l {
        List::Nil => 0,
        List::Cons(_, rest) => 1 + length(rest),
    }
}

fn main() {
    let leaf = |value| Node { value, kids: Hold { all: Vec::new() } };
    let root = Node { value: 1, kids: Hold { all: vec![leaf(2), leaf(3)] } };
    println!("{}", total(&root));
    println!("{}", length(&List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))))));
}
