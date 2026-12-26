//! `enumerate().peekable()` over the program's own iterator, held in a local, peeked and then walked, with
//! and without drop work, as regex's `replacen`.
use std::cell::RefCell;

struct Pool { free: RefCell<Vec<u32>>, word: String }
struct Guard<'a> { pool: &'a Pool, value: u32 }
impl Drop for Guard<'_> { fn drop(&mut self) { println!("back {}", self.value); self.pool.free.borrow_mut().push(self.value); } }

struct Finds<'r, 'h> { guard: Guard<'r>, text: &'h str, at: usize }
impl Iterator for Finds<'_, '_> {
    type Item = (usize, usize);
    fn next(&mut self) -> Option<(usize, usize)> {
        let word = &self.guard.pool.word;
        let start = self.at + self.text[self.at..].find(word.as_str())?;
        println!("found {start}");
        self.at = start + word.len();
        Some((start, self.at))
    }
}

struct Plain<'h> { text: &'h str, at: usize }
impl Iterator for Plain<'_> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        println!("looks from {}", self.at);
        let start = self.at + self.text[self.at..].find('b')?;
        self.at = start + 1;
        Some(start)
    }
}

impl Pool {
    fn finds<'r, 'h>(&'r self, text: &'h str) -> Finds<'r, 'h> {
        let value = self.free.borrow_mut().pop().unwrap_or(9);
        Finds { guard: Guard { pool: self, value }, text, at: 0 }
    }
    fn replaced(&self, text: &str, limit: usize, with: &str) -> String {
        let mut it = self.finds(text).enumerate().peekable();
        if it.peek().is_none() { return text.to_string(); }
        let mut new = String::with_capacity(text.len());
        let mut last = 0;
        for (i, m) in it {
            new.push_str(&text[last..m.0]);
            new.push_str(with);
            last = m.1;
            if limit > 0 && i >= limit - 1 { break; }
        }
        new.push_str(&text[last..]);
        new
    }
}

fn plain(text: &str, limit: usize) -> Vec<(usize, usize)> {
    let mut it = Plain { text, at: 0 }.enumerate().peekable();
    if it.peek().is_none() { return vec![(99, 99)]; }
    let mut out = vec![];
    for (i, at) in it {
        out.push((i, at));
        if limit > 0 && i >= limit - 1 { break; }
    }
    out
}

struct Up(u32);
impl Iterator for Up { type Item = u32; fn next(&mut self) -> Option<u32> { self.0 += 1; println!("up {}", self.0); Some(self.0) } }

fn endless() -> u32 {
    let mut it = Up(0).peekable();
    let mut sum = 0;
    while let Some(n) = it.peek() { if *n > 3 { break; } sum += it.next().unwrap(); }
    println!("{:?} {:?} {:?}", it.peek().copied(), it.next(), it.next());
    for n in it { if n > 7 { break; } sum += n; }
    sum
}

fn main() {
    println!("{}", endless());
    let pool = Pool { free: RefCell::new(vec![1]), word: "ab".to_string() };
    println!("{}", pool.replaced("xabyabzab", 0, "-"));
    println!("{}", pool.replaced("xabyabzab", 2, "-"));
    println!("{}", pool.replaced("none", 0, "-"));
    println!("{:?}", pool.free.borrow());
    println!("{:?} {:?} {:?}", plain("abcb", 0), plain("abcb", 1), plain("x", 0));
}
