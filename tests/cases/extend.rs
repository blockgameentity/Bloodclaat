use std::collections::{HashSet, VecDeque};

#[derive(Clone)]
struct Words<'a> { rest: &'a str }
impl<'a> Iterator for Words<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        if self.rest.is_empty() { return None; }
        let (head, tail) = self.rest.split_at(1);
        self.rest = tail;
        Some(head)
    }
}

pub fn run() -> String {
    let mut s = String::new();
    s.extend(Words { rest: "abc" });
    let w = Words { rest: "xy" };
    s.extend(w.clone());
    let mut v: Vec<&str> = Vec::new();
    v.extend(w);
    let mut q: VecDeque<u32> = VecDeque::new();
    q.extend([1, 2, 3].iter());
    let mut h = HashSet::new();
    h.extend(vec![4u32, 4, 5]);
    let mut t = s.clone();
    t.extend("12".chars().map(|c| c));
    format!("{s} {t} {v:?} {} {}", q.len(), h.len())
}
