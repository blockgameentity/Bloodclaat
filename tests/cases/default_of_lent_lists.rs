//! A derived `Default` of a struct that lends lists, and a struct update from it.

#[derive(Debug, Clone, PartialEq)]
struct Shot {
    name: String,
    at: u32,
}

#[derive(Debug, Clone, Copy, Default)]
struct Spared<'a> {
    events: &'a [u32],
    shots: &'a [Shot],
}

fn left(all: &[u32], shots: &[Shot], spared: Spared<'_>) -> (Vec<u32>, usize) {
    let events = all.iter().copied().filter(|e| !spared.events.contains(e)).collect();
    (events, shots.iter().filter(|s| !spared.shots.iter().any(|k| k.at == s.at)).count())
}

fn main() {
    let shots = vec![Shot { name: "a".into(), at: 1 }, Shot { name: "b".into(), at: 2 }];
    let kept = [2, 3];
    let none = Spared::default();
    let some = Spared { events: &kept, ..none };
    let both = Spared { shots: &shots[1..], ..some };
    println!("{none:?} {some:?} {both:?}");
    for s in [none, some, both] {
        println!("{:?} {:?}", left(&[1, 2, 3, 4], &shots, s), s.shots.first().map(|s| s.name.as_str()));
    }
    println!("{:?} {}", both.events, shots.len());
}
