// A tree of any type, and a struct that holds trees of one: written as the copy at that type.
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
