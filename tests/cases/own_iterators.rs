//! The crate's own `Iterator` and `IntoIterator` impls, stepped and looped over directly,
//! stored, returned and through an associated type.
pub struct Countdown {
    at: u64,
}

impl Iterator for Countdown {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        if self.at == 0 {
            return None;
        }
        self.at -= 1;
        Some(self.at)
    }
}

pub struct Bag {
    items: Vec<u64>,
}

impl IntoIterator for Bag {
    type Item = u64;
    type IntoIter = std::vec::IntoIter<u64>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

pub struct Limit(u64);

impl IntoIterator for Limit {
    type Item = u64;
    type IntoIter = Countdown;
    fn into_iter(self) -> Countdown {
        Countdown { at: self.0 }
    }
}

trait Shelf {
    type Item;
    fn first(&self) -> Self::Item;
}

struct Pair([u64; 2]);

impl Shelf for Pair {
    type Item = u64;
    fn first(&self) -> <Self as Shelf>::Item {
        self.0[0]
    }
}

impl<'a> IntoIterator for &'a Bag {
    type Item = &'a u64;
    type IntoIter = std::slice::Iter<'a, u64>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

struct Walker {
    rest: std::vec::IntoIter<u64>,
}

impl Walker {
    fn step(&mut self) -> Option<u64> {
        self.rest.next()
    }
}

fn numbers(n: u64) -> std::vec::IntoIter<u64> {
    let v: Vec<u64> = (0..n).collect();
    v.into_iter()
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u64> {
        if self.at == 0 {
            return None;
        }
        self.at -= 1;
        Some(100 + self.at)
    }
}

/// Taken from both ends, stored or not.
fn ends(out: &mut String) {
    let mut left = numbers(5);
    out.push_str(&format!("{:?} {:?}\n", left.next_back(), left.next()));
    for x in &mut left {
        out.push_str(&format!("middle {x}\n"));
    }
    out.push_str(&format!("{:?}\n", left.next_back()));
    let v = vec![1u64, 2, 3];
    out.push_str(&format!("{:?}\n", v.iter().next_back()));
    let path = String::from("a/b/c");
    out.push_str(&format!("{:?}\n", path.split('/').next_back()));
}

struct Span {
    left: std::ops::Range<u64>,
}

impl Span {
    fn take(&mut self) -> Option<u64> {
        self.left.next()
    }
}

/// Ranges stepped in place, hints and searches by key or from the back.
fn hints(out: &mut String) {
    let mut span = Span { left: 2..9 };
    out.push_str(&format!("{:?} {:?} {:?}\n", span.take(), span.take(), span.left.next_back()));
    for i in &mut span.left {
        if i == 5 {
            break;
        }
    }
    out.push_str(&format!("{} {}\n", span.left.start, span.left.end));
    let c = Countdown { at: 3 };
    out.push_str(&format!("{:?}\n", c.size_hint()));
    let it = numbers(3);
    out.push_str(&format!("{:?}\n", it.size_hint()));
    let v = vec![(1u64, 9u64), (4, 8), (7, 7), (4, 2)];
    out.push_str(&format!("{:?} {:?}\n", v.iter().rposition(|p| p.0 == 4), v.iter().rposition(|p| p.0 == 5)));
    let sorted = vec![(1u64, 9u64), (4, 8), (7, 7)];
    out.push_str(&format!("{:?} {:?}\n", sorted.binary_search_by_key(&4, |p| p.0), sorted.binary_search_by_key(&5, |&(k, _)| k)));
}

pub fn run() -> String {
    let mut out = String::new();
    let mut c = Countdown { at: 4 };
    let a = c.next();
    out.push_str(&format!("{a:?} {}\n", c.next().unwrap_or(7)));

    for x in Limit(3) {
        out.push_str(&format!("limit {x}\n"));
    }
    let mut it = Limit(2).into_iter();
    while let Some(x) = it.next() {
        out.push_str(&format!("stepped {x}\n"));
    }

    let bag = Bag { items: vec![8, 9, 10] };
    let mut args = bag.into_iter();
    out.push_str(&format!("{:?} {:?}\n", args.next(), args.next()));
    for x in args {
        out.push_str(&format!("rest {x}\n"));
    }
    for x in (Bag { items: vec![1, 2] }) {
        out.push_str(&format!("bag {x}\n"));
    }
    out.push_str(&format!("{}\n", Pair([5, 6]).first()));
    let shelf = Bag { items: vec![3, 4] };
    for x in &shelf {
        out.push_str(&format!("borrowed {x}\n"));
    }
    let mut w = Walker { rest: numbers(4) };
    out.push_str(&format!("{:?} {:?}\n", w.step(), w.step()));
    for x in w.rest {
        out.push_str(&format!("stored {x}\n"));
    }
    for x in numbers(2) {
        out.push_str(&format!("returned {x}\n"));
    }
    let mut back = Countdown { at: 3 };
    out.push_str(&format!("{:?} {:?}\n", back.next_back(), back.next()));
    ends(&mut out);
    hints(&mut out);
    out
}
