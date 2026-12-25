// `&[]` lent as a slice of values with drop work: nothing is dropped for it.
use std::cell::Cell;
thread_local! { static DROPS: Cell<u32> = Cell::new(0); }
struct Node { kind: Kind }
enum Kind { Leaf, Concat(Vec<Node>) }
impl Drop for Node { fn drop(&mut self) { DROPS.with(|d| d.set(d.get() + 1)); } }
fn count(node: &Node) -> u32 {
    let subs: &[Node] = match node.kind { Kind::Leaf => &[], Kind::Concat(ref subs) => subs };
    1 + subs.iter().map(count).sum::<u32>()
}
pub fn run() -> String {
    let made = {
        let leaf = || Node { kind: Kind::Leaf };
        let tree = Node { kind: Kind::Concat(vec![leaf(), Node { kind: Kind::Concat(vec![leaf()]) }]) };
        format!("{} {}", count(&tree), DROPS.with(Cell::get))
    };
    format!("{made} {}", DROPS.with(Cell::get))
}
