//! A local that holds a reference and is pointed further down a tree, as a visitor does.
#[derive(Clone)]
enum Tree {
    Leaf(String),
    Group(Box<Tree>),
}

struct Holder {
    tree: Tree,
}

fn depth(holder: &Holder) -> (u32, String) {
    let mut at = &holder.tree;
    let mut deep = 0;
    loop {
        match *at {
            Tree::Group(ref child) => {
                at = child;
                deep += 1;
            }
            Tree::Leaf(ref name) => return (deep, name.clone()),
        }
    }
}

fn main() {
    let holder = Holder { tree: Tree::Group(Box::new(Tree::Group(Box::new(Tree::Leaf(String::from("end")))))) };
    let (deep, name) = depth(&holder);
    println!("{deep} {name} {}", depth(&holder).0);
}
