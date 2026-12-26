// clap's `Values<T>`: a struct that keeps `list.into_iter().flatten().map(f)`, `f` a function pointer.
// `f` runs as an item is asked for, so what is never asked for never panics.
use std::iter::{Flatten, Map};
use std::vec::IntoIter;

#[derive(Clone, Debug)]
struct Raw(String);

trait Read: Sized {
    fn read(raw: Raw) -> Self;
}

impl Read for u32 {
    fn read(raw: Raw) -> u32 {
        raw.0.parse().expect("a number")
    }
}

impl Read for String {
    fn read(raw: Raw) -> String {
        format!("<{}>", raw.0)
    }
}

fn read_one<T: Read>(raw: Raw) -> T {
    T::read(raw)
}

#[derive(Clone)]
struct Values<T> {
    iter: Map<Flatten<IntoIter<Vec<Raw>>>, fn(Raw) -> T>,
    len: usize,
}

impl<T> Iterator for Values<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if let Some(next) = self.iter.next() {
            self.len -= 1;
            Some(next)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<T> DoubleEndedIterator for Values<T> {
    fn next_back(&mut self) -> Option<T> {
        if let Some(next) = self.iter.next_back() {
            self.len -= 1;
            Some(next)
        } else {
            None
        }
    }
}

impl<T> ExactSizeIterator for Values<T> {}

impl<T> Default for Values<T> {
    fn default() -> Self {
        let empty: Vec<Vec<Raw>> = Vec::new();
        Values { iter: empty.into_iter().flatten().map(|_| unreachable!("nothing is kept")), len: 0 }
    }
}

struct Matched {
    vals: Vec<Vec<Raw>>,
}

impl Matched {
    fn into_flat(self) -> Flatten<IntoIter<Vec<Raw>>> {
        self.vals.into_iter().flatten()
    }
}

fn values<T: Read>(groups: &[&[&str]]) -> Option<Values<T>> {
    let vals: Vec<Vec<Raw>> = groups.iter().map(|g| g.iter().map(|s| Raw(s.to_string())).collect()).collect();
    let len = vals.iter().map(|g| g.len()).sum();
    if len == 0 {
        return None;
    }
    let values = Matched { vals }.into_flat();
    let values = Values { iter: values.map(read_one), len };
    Some(values)
}

fn main() {
    let texts: Vec<String> = values::<String>(&[&["a", "b"], &[], &["c"]]).map(|v| v.collect()).unwrap_or_default();
    println!("{texts:?}");
    let mut numbers = values::<u32>(&[&["7", "8"], &["9", "ten"]]).unwrap();
    println!("{:?} {}", numbers.next(), numbers.len());
    let again = numbers.clone();
    println!("{:?} {:?}", numbers.next(), numbers.next());
    println!("{} {}", numbers.len(), again.len());
    let mut ends = values::<String>(&[&["x", "y", "z"]]).unwrap();
    println!("{:?} {:?} {:?} {:?}", ends.next_back(), ends.next(), ends.next_back(), ends.next());
    println!("{}", values::<u32>(&[&[]]).is_none());
    let mut none = Values::<u32>::default();
    println!("{:?} {}", none.next(), none.len());
    println!("{:?}", values::<String>(&[]).unwrap_or_default().next_back());
    for v in values::<u32>(&[&["1"], &["2"]]).unwrap() {
        println!("{v}");
    }
}
