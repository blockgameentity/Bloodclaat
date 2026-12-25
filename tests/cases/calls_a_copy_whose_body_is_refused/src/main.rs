//@ gaps-in: tree
fn main() {
    let node = tree::Node { children: Vec::new(), seen: 2 };
    let n = std::hint::black_box(1);
    let total = if n > 5 { tree::walk(&node, vec![String::from("a")].into_iter()) } else { node.seen + n };
    println!("{total}");
}
