//! Associated types returned by trait methods: one implementer owned and growable, one borrowed.

use std::collections::HashMap;
trait Visitor {
    type Out;
    const TAG: u32;
    fn visit(&mut self, n: u32) -> Self::Out;
    fn twice(&mut self, n: u32) -> (Self::Out, Self::Out) {
        let a = self.visit(n);
        let b = self.visit(n + 1);
        (a, b)
    }
}
struct Sum(u32);
struct Names {
    seen: Vec<String>,
}
impl Visitor for Sum {
    type Out = u32;
    const TAG: u32 = 7;
    fn visit(&mut self, n: u32) -> u32 {
        self.0 += n;
        self.0
    }
}
impl Visitor for Names {
    type Out = String;
    const TAG: u32 = 9;
    fn visit(&mut self, n: u32) -> String {
        self.seen.push(format!("n{n}"));
        self.seen.join("-")
    }
}
fn drive<V: Visitor>(v: &mut V, upto: u32) -> (V::Out, u32) {
    let mut last = v.visit(0);
    for i in 1..upto {
        last = v.visit(i);
    }
    (last, V::TAG)
}
struct Count {
    n: u32,
}
impl Iterator for Count {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            None
        } else {
            self.n -= 1;
            Some(self.n)
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Key {
    A(u8),
    B { s: String },
}
pub fn run() -> String {
    let mut s = Sum(1);
    let mut n = Names { seen: vec![] };
    let a = drive(&mut s, 4);
    let b = drive(&mut n, 3);
    let c = s.twice(5);
    let d = n.twice(8);
    let e: Vec<u32> = Count { n: 4 }.collect();
    let mut t = 0;
    for x in (Count { n: 5 }) {
        t = t * 10 + x;
    }
    let mut m: HashMap<Key, u32> = HashMap::new();
    m.insert(Key::A(1), 5);
    *m.entry(Key::B { s: "q".into() }).or_insert(1) += 6;
    let mut keys: Vec<_> = m.iter().map(|(k, v)| (k.clone(), *v)).collect();
    keys.sort();
    format!("{a:?} {b:?} {c:?} {d:?} {e:?} {t} {keys:?} {}", titles())
}
struct Titles {
    one: &'static str,
}
impl Visitor for Titles {
    type Out = &'static str;
    const TAG: u32 = 11;
    fn visit(&mut self, _n: u32) -> &'static str {
        self.one
    }
}
pub fn titles() -> String {
    let mut t = Titles { one: "a" };
    let first = drive(&mut t, 2);
    let both = t.twice(1);
    format!("{first:?} {both:?}")
}
