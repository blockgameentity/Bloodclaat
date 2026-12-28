//! A derived `Clone` over parts that write their own: a cached size in an atomic, as in protobuf's messages, and what
//! prometheus holds behind an `Arc`, whose own `clone` is not asked for.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, Default)]
struct CachedSize {
    size: AtomicUsize,
}

impl Clone for CachedSize {
    fn clone(&self) -> CachedSize {
        CachedSize { size: AtomicUsize::new(self.size.load(Ordering::Relaxed)) }
    }
}

#[derive(Clone, Debug, Default)]
struct Special {
    unknown: Option<Vec<u32>>,
    cached: CachedSize,
}

#[derive(Clone, Debug, Default)]
struct Pair {
    name: Option<String>,
    special: Special,
}

#[derive(Clone, Debug)]
enum Part {
    Empty,
    One(Pair),
    Both { left: Option<Pair>, count: u32 },
}

#[derive(Clone)]
struct Tree {
    pair: Pair,
    seen: Arc<Mutex<u32>>,
    kids: Vec<Tree>,
}

struct Desc {
    pairs: Vec<Pair>,
}

fn pairs_of(d: &Desc) -> Vec<Pair> {
    if d.pairs.len() > 5 {
        return Vec::new();
    }
    d.pairs.clone()
}

trait Builder {
    fn build(&self, n: u32) -> String;
}

struct Counter {
    label: &'static str,
}

impl Clone for Counter {
    fn clone(&self) -> Self {
        println!("a counter is cloned");
        Counter { label: "copy" }
    }
}

impl Builder for Counter {
    fn build(&self, n: u32) -> String {
        format!("{} {}", self.label, n)
    }
}

struct Core<T: Builder> {
    builder: T,
    made: Mutex<u32>,
}

#[derive(Clone)]
struct Metrics<T: Builder> {
    core: Arc<Core<T>>,
}

trait Collector {
    fn collect(&self) -> String;
}

impl Collector for Metrics<Counter> {
    fn collect(&self) -> String {
        let mut made = self.core.made.lock().unwrap();
        *made += 1;
        self.core.builder.build(*made)
    }
}

fn size(p: &Pair) -> usize {
    p.special.cached.size.load(Ordering::Relaxed)
}

fn main() {
    let d = Desc { pairs: vec![Pair { name: Some("a".to_string()), ..Default::default() }, Pair::default()] };
    d.pairs[0].special.cached.size.store(3, Ordering::Relaxed);
    let copy = pairs_of(&d);
    copy[0].special.cached.size.store(8, Ordering::Relaxed);
    println!("{} {} {:?} {:?}", size(&d.pairs[0]), size(&copy[0]), copy[0].name, copy[1].special.unknown);

    let part = Part::Both { left: Some(copy[0].clone()), count: 2 };
    let again = part.clone();
    if let Part::Both { left: Some(p), .. } = &part {
        p.special.cached.size.store(1, Ordering::Relaxed);
    }
    println!("{:?}\n{:?}", part, again);
    println!("{:?} {:?}", Part::Empty.clone(), Part::One(Pair::default()).clone());

    let leaf = Tree { pair: Pair::default(), seen: Arc::new(Mutex::new(0)), kids: vec![] };
    let tree = Tree { pair: Pair::default(), seen: leaf.seen.clone(), kids: vec![leaf] };
    let other = tree.clone();
    other.kids[0].pair.special.cached.size.store(5, Ordering::Relaxed);
    *other.kids[0].seen.lock().unwrap() += 4;
    println!("{} {}", size(&tree.kids[0].pair), size(&other.kids[0].pair));
    println!("{} {}", tree.seen.lock().unwrap(), Arc::strong_count(&tree.seen));
    drop(other);
    println!("{}", Arc::strong_count(&tree.seen));

    let m = Metrics { core: Arc::new(Core { builder: Counter { label: "first" }, made: Mutex::new(0) }) };
    let all: Vec<Box<dyn Collector>> = vec![Box::new(m.clone()), Box::new(m.clone())];
    for c in all {
        println!("{}", c.collect());
    }
    println!("{}", m.collect());
}
