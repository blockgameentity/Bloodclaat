//! `&caps[i]` where `index` answers bytes that a value made on the way lends from what `self` borrows.
use std::ops::{Index, Range};

#[derive(Clone, Copy)]
struct Match<'h> {
    haystack: &'h [u8],
    start: usize,
    end: usize,
}

impl<'h> Match<'h> {
    fn new(haystack: &'h [u8], start: usize, end: usize) -> Match<'h> {
        Match { haystack, start, end }
    }
    fn range(&self) -> Range<usize> {
        self.start..self.end
    }
    fn as_bytes(&self) -> &'h [u8] {
        &self.haystack[self.range()]
    }
}

struct Captures<'h> {
    haystack: &'h [u8],
    spans: Vec<Option<(usize, usize)>>,
    names: Vec<String>,
}

impl<'h> Captures<'h> {
    fn get(&self, i: usize) -> Option<Match<'h>> {
        self.spans.get(i).copied().flatten().map(|s| Match::new(self.haystack, s.0, s.1))
    }
    fn name(&self, name: &str) -> Option<Match<'h>> {
        self.names.iter().position(|n| n == name).and_then(|i| self.get(i))
    }
}

impl<'h> Index<usize> for Captures<'h> {
    type Output = [u8];
    fn index<'a>(&'a self, i: usize) -> &'a [u8] {
        self.get(i).map(|m| m.as_bytes()).unwrap_or_else(|| panic!("no group at index '{i}'"))
    }
}

impl<'h, 'i> Index<&'i str> for Captures<'h> {
    type Output = [u8];
    fn index<'a>(&'a self, name: &'i str) -> &'a [u8] {
        self.name(name).map(|m| m.as_bytes()).unwrap_or_else(|| panic!("no group named '{name}'"))
    }
}

fn main() {
    let text = b"key = value".to_vec();
    let caps = Captures {
        haystack: &text,
        spans: vec![Some((0, 11)), Some((0, 3)), None, Some((6, 11))],
        names: vec!["all".into(), "key".into(), "none".into(), "value".into()],
    };
    println!("{:?} {:?}", &caps[1], &caps[3]);
    let v = &caps["value"];
    println!("{} {}", v.len(), String::from_utf8_lossy(&caps["key"]));
    println!("{:?}", caps[0].iter().filter(|b| **b == b'e').count());
    println!("{:?}", &caps[2]);
}
