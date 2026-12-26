//! `find`, `last` and `min_by_key` over `iter()` of a list of references: each answers a `&&T`.
#[derive(Clone, Debug)]
struct Licence {
    id: u32,
    from: String,
    used: u32,
    agreed: u32,
}

fn attribute(active: &[Licence]) -> Option<u32> {
    let mut by_start: Vec<&Licence> = active.iter().collect();
    by_start.sort_by_key(|l| (l.from.clone(), l.id));
    if let Some(l) = by_start.iter().find(|l| l.used < l.agreed) {
        return Some(l.id);
    }
    by_start.last().map(|l| l.id + 100)
}

fn least(active: &[Licence]) -> String {
    let all: Vec<&Licence> = active.iter().filter(|l| l.agreed > 0).collect();
    let least = all.iter().min_by_key(|l| l.used);
    let last = all.iter().last();
    format!("{:?} {:?}", least.map(|l| l.id), last.map(|l| l.from.as_str()))
}

fn main() {
    let l = |id, from: &str, used| Licence { id, from: from.into(), used, agreed: 3 };
    let some = [l(1, "b", 3), l(2, "c", 1), l(3, "a", 3), l(4, "d", 0)];
    println!("{:?} {:?} {:?}", attribute(&some), attribute(&some[..1]), attribute(&[]));
    println!("{} {}", least(&some), least(&[]));
}
