//! `Arc` and `Rc` of values nothing can change through them: each holder behaves as if it had its own.
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Debug)]
struct Config {
    name: Arc<str>,
    sizes: Arc<Vec<u32>>,
}

struct Tree {
    value: u32,
    kids: Vec<Rc<Tree>>,
}

fn total(t: &Tree) -> u32 {
    t.value + t.kids.iter().map(|k| total(k)).sum::<u32>()
}

fn grown(c: &Config) -> Config {
    let mut next = c.clone();
    Arc::make_mut(&mut next.sizes).push(9);
    next
}

fn first(sizes: &[u32]) -> u32 {
    sizes[0]
}

pub fn run() -> String {
    let c = Config { name: Arc::from("base"), sizes: Arc::new(vec![3, 4]) };
    let d = grown(&c);
    let same = Arc::clone(&c.sizes);
    let leaf = Rc::new(Tree { value: 2, kids: Vec::new() });
    let root = Tree { value: 1, kids: vec![Rc::clone(&leaf), leaf.clone()] };
    let text = Arc::new(String::from("abc"));
    format!(
        "{} {} {:?} {:?} {} {} {} {} {:?}",
        c.name, c.name.len(), c.sizes, d.sizes, same.len() + first(&same) as usize, total(&root), leaf.value, text.len(), text
    )
}
