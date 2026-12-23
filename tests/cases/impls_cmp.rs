//! Hand-written `PartialEq`, `Ord`, `PartialOrd` and `Hash`, which operators, collections and derives use.
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::cmp::Ordering;

/// Equal and ordered by `id` alone, in reverse.
struct Key {
    id: u32,
    noise: u32,
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl Eq for Key {}
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        other.id.cmp(&self.id)
    }
}
impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Pair {
    key: Key,
    tag: u8,
}

enum Shape {
    Dot,
    Line(u32),
    Path { points: Vec<u32>, closed: bool },
}

impl PartialEq for Shape {
    fn eq(&self, other: &Shape) -> bool {
        match (self, other) {
            (Shape::Dot, Shape::Dot) => true,
            (Shape::Line(a), Shape::Line(b)) => a % 10 == b % 10,
            (Shape::Path { points: a, .. }, Shape::Path { points: b, .. }) => a.len() == b.len(),
            _ => false,
        }
    }
}
impl Eq for Shape {}
impl Hash for Shape {
    fn hash<H: Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
        match self {
            Shape::Dot => {}
            Shape::Line(a) => (a % 10).hash(state),
            Shape::Path { points, .. } => state.write_usize(points.len()),
        }
    }
}

/// Only partly ordered: odd and even do not compare.
struct Level(u32);
impl PartialEq for Level {
    fn eq(&self, other: &Level) -> bool {
        self.0 == other.0
    }
}
impl PartialOrd for Level {
    fn partial_cmp(&self, other: &Level) -> Option<Ordering> {
        if self.0 % 2 == other.0 % 2 {
            Some(self.0.cmp(&other.0))
        } else {
            None
        }
    }
}

/// Arithmetic inside a method of a trait.
struct Sum(u8, u8);
impl PartialEq for Sum {
    fn eq(&self, other: &Sum) -> bool {
        self.0 + self.1 == other.0 + other.1
    }
}

struct Name(u32);
impl PartialEq<u32> for Name {
    fn eq(&self, other: &u32) -> bool {
        self.0 == *other + 1
    }
}

struct Holder<T> {
    item: T,
    seen: u32,
}
impl<T: PartialEq> PartialEq for Holder<T> {
    fn eq(&self, other: &Self) -> bool {
        self.item == other.item
    }
}

fn same<T: PartialEq>(a: &T, b: &T) -> bool {
    a == b
}

fn key(id: u32, noise: u32) -> Key {
    Key { id, noise }
}

pub fn run() -> String {
    let mut out = String::new();
    let (a, b, c) = (key(1, 1), key(1, 2), key(2, 3));
    out.push_str(&format!("{} {} {} {} {}\n", a == b, a != b, a.eq(&c), a.ne(&c), same(&a, &b)));
    out.push_str(&format!("{} {} {} {}\n", a < c, a <= b, a > c, a >= c));
    let order = |o: Ordering| match o {
        Ordering::Less => 1,
        Ordering::Equal => 2,
        Ordering::Greater => 3,
    };
    out.push_str(&format!("{} {} {}\n", order(a.cmp(&c)), order(c.cmp(&a)), order(a.partial_cmp(&b).unwrap())));
    let mut map = HashMap::new();
    map.insert(key(1, 9), 5);
    map.insert(key(1, 10), 6);
    map.insert(key(3, 0), 7);
    out.push_str(&format!("{} {} {}\n", map.len(), map.get(&a).copied().unwrap_or(0), map.contains_key(&c)));
    let mut keys = vec![key(1, 0), key(3, 0), key(2, 0)];
    keys.sort();
    out.push_str(&format!("{} {} {} {}\n", keys[0].id, keys[1].id, keys[2].id, keys.contains(&b)));
    let pairs = Pair { key: key(4, 1), tag: 1 } == Pair { key: key(4, 2), tag: 1 };
    out.push_str(&format!("{} {}\n", pairs, Some(key(5, 1)) == Some(key(5, 2))));
    let mut shapes = HashSet::new();
    shapes.insert(Shape::Dot);
    shapes.insert(Shape::Line(3));
    shapes.insert(Shape::Line(13));
    shapes.insert(Shape::Path { points: vec![1, 2], closed: true });
    shapes.insert(Shape::Path { points: vec![3, 4], closed: false });
    out.push_str(&format!("{} {}\n", shapes.len(), shapes.contains(&Shape::Line(23))));
    let (low, high, odd) = (Level(2), Level(4), Level(3));
    out.push_str(&format!("{} {} {} {}", low < high, low <= low, high > low, high >= low));
    out.push_str(&format!(" {} {} {} {}\n", low < odd, low > odd, low <= odd, low >= odd));
    out.push_str(&format!("{} {} {}\n", Name(5) == 4, Name(5) == 5, Name(5) != 4));
    let one = Holder { item: key(7, 1), seen: 1 };
    let two = Holder { item: key(7, 2), seen: 2 };
    out.push_str(&format!("{} {}\n", one == two, one.seen + two.seen));
    out.push_str(&format!("{}\n", Sum(200, 100) == Sum(44, 0)));
    out
}
