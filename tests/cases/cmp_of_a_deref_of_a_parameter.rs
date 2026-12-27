use std::cmp::Ordering;
use std::ops::Deref;

// `self.deref().cmp(other.deref())`, both lent, of a parameter, as zerovec's `VarZeroCow`.
struct Held<V> {
    of: Vec<V>,
}

impl<V> Deref for Held<V> {
    type Target = V;
    fn deref(&self) -> &V {
        &self.of[0]
    }
}

impl<V: Ord> PartialEq for Held<V> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl<V: Ord> Eq for Held<V> {}
impl<V: Ord> PartialOrd for Held<V> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<V: Ord> Ord for Held<V> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.deref().cmp(other.deref())
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Name {
    text: String,
}

fn name(text: &str) -> Held<Name> {
    Held { of: vec![Name { text: text.to_string() }] }
}

fn main() {
    let (a, b) = (Held { of: vec![1u32] }, Held { of: vec![2u32] });
    println!("{:?} {:?} {}", a.cmp(&b), b.cmp(&a), a == b);
    println!("{:?} {}", name("a").cmp(&name("b")), name("a") < name("b"));
}
