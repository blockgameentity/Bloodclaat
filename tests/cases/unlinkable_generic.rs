// A generic type that holds itself does not link in Blood: what names it is a gap, not a
// translation that `blood check` passes and the build refuses.
//@ gap: unlinkable_generic::Tree is or holds a generic type that holds itself
//@ gap: unlinkable_generic::Forest is or holds a generic type that holds itself

enum Tree<T> {
    Leaf(T),
    Node(Vec<Tree<T>>),
}

// It holds one only at a fixed argument.
struct Forest {
    trees: Vec<Tree<u32>>,
}

fn count<T>(t: &Tree<T>) -> u32 {
    match t {
        Tree::Leaf(_) => 1,
        Tree::Node(kids) => kids.iter().map(count).sum(),
    }
}

fn size(f: &Forest) -> usize {
    f.trees.len()
}

fn show() {
    let f = Forest { trees: vec![Tree::Node(vec![Tree::Leaf(3)])] };
    println!("{} {}", count(&f.trees[0]), size(&f));
}

fn main() {
    show();
}
