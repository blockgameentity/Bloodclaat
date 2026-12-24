// A generic type that holds itself through the variants of a `dyn` enum does not link either.
//@ gap: unlinkable_dyn::Node is or holds a generic type that holds itself

trait Shape {
    fn area(&self) -> u32;
}

struct Leaf(u32);

struct Node<T> {
    value: T,
    child: Box<dyn Shape>,
}

impl Shape for Leaf {
    fn area(&self) -> u32 {
        self.0
    }
}

impl Shape for Node<u32> {
    fn area(&self) -> u32 {
        self.value + self.child.area()
    }
}

fn show() {
    let n: Node<u32> = Node { value: 1, child: Box::new(Node { value: 2, child: Box::new(Leaf(3)) }) };
    println!("{}", n.area());
}

fn main() {
    show();
}
