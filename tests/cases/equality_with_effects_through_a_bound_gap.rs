//@ gap: an == that needs effects, called through a bound
// An `==` written by hand that reads through raw pointers, asked for by what knows the type by `T: PartialEq` only,
// or compares what holds it: Blood keeps the method of a trait pure.
#[derive(Clone)]
struct Tag {
    bytes: [u8; 4],
}

fn same(a: &[u8], b: &[u8]) -> bool {
    let mut diff = (a.len() ^ b.len()) as u8;
    let (p, q) = (a.as_ptr(), b.as_ptr());
    for n in 0..a.len() {
        unsafe { diff |= *p.add(n) ^ *q.add(n) }
    }
    diff == 0
}

impl PartialEq for Tag {
    fn eq(&self, other: &Tag) -> bool {
        same(&self.bytes, &other.bytes)
    }
}

struct Pair<T> {
    left: T,
    right: T,
}

impl<T: PartialEq> Pair<T> {
    fn even(&self) -> bool {
        self.left == self.right
    }
}

fn tag(n: u8) -> Tag {
    Tag { bytes: [n; 4] }
}

fn alike<T: PartialEq>(a: &T, b: &T) -> bool {
    a == b
}

fn main() {
    println!("{} {}", tag(1) == tag(1), tag(1) != tag(1));
    println!("{} {}", alike(&tag(1), &tag(1)), alike(&1, &2));
    println!("{}", Pair { left: tag(1), right: tag(2) }.even());
    let all = vec![tag(1), tag(2)];
    println!("{} {}", all == vec![tag(1)], all.contains(&tag(2)));
    println!("{}", Some(tag(1)) == Some(tag(2)));
}
