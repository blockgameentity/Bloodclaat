//! An iterator that holds what goes back to its pool as it ends, walked by `for`, as regex's `find_iter`.
use std::sync::Mutex;

struct Pool { free: Mutex<Vec<Box<Cache>>> }
#[derive(Debug, Default)]
struct Cache { used: usize }

struct Guard<'a> { pool: &'a Pool, value: Option<Box<Cache>> }

impl Pool {
    fn get(&self) -> Guard<'_> {
        let value = self.free.lock().unwrap().pop().unwrap_or_default();
        Guard { pool: self, value: Some(value) }
    }
}
impl Drop for Guard<'_> {
    fn drop(&mut self) { if let Some(v) = self.value.take() { self.pool.free.lock().unwrap().push(v); } }
}

struct Regex { pool: Pool, word: String }
struct Found<'h> { text: &'h str, start: usize, end: usize }
struct Searcher<'h> { text: &'h str, at: usize }
struct FindMatches<'r, 'h> { re: &'r Regex, cache: Guard<'r>, it: Searcher<'h> }
struct Matches<'r, 'h> { haystack: &'h str, it: FindMatches<'r, 'h> }

impl Regex {
    fn inner<'r, 'h>(&'r self, text: &'h str) -> FindMatches<'r, 'h> {
        let cache = self.pool.get();
        let it = Searcher { text, at: 0 };
        FindMatches { re: self, cache, it }
    }
    fn find_iter<'r, 'h>(&'r self, haystack: &'h str) -> Matches<'r, 'h> { Matches { haystack, it: self.inner(haystack) } }
}

impl Iterator for FindMatches<'_, '_> {
    type Item = (usize, usize);
    fn next(&mut self) -> Option<(usize, usize)> {
        self.cache.value.as_mut().unwrap().used += 1;
        let from = self.it.at;
        let start = from + self.it.text[from..].find(self.re.word.as_str())?;
        self.it.at = start + self.re.word.len();
        Some((start, self.it.at))
    }
}

impl<'h> Iterator for Matches<'_, 'h> {
    type Item = Found<'h>;
    fn next(&mut self) -> Option<Found<'h>> {
        self.it.next().map(|(start, end)| Found { text: self.haystack, start, end })
    }
}

impl<'h> Found<'h> { fn as_str(&self) -> &'h str { &self.text[self.start..self.end] } }

fn main() {
    let re = Regex { pool: Pool { free: Mutex::new(vec![]) }, word: "ab".to_string() };
    for t in ["abxab", "none", "ab"] {
        println!("in {t}");
        for m in re.find_iter(t) { println!("  {} {} {}", m.start, m.end, m.as_str()); }
        for m in re.find_iter(t) { if m.start == 0 { break; } println!("not first"); }
        println!("{:?}", re.pool.free.lock().unwrap());
    }
}
