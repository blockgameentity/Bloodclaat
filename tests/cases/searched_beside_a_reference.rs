//! A cursor over a borrowed slice, moved on by a closure that names a borrowed struct and a cache
//! beside it, in an iterator that a function makes: as regex-automata's `FindMatches`.
struct Meta { word: Vec<u8> }

struct Input<'h> { text: &'h [u8], from: usize }

struct Searcher<'h> { input: Input<'h>, last: Option<usize> }

#[derive(Default)]
struct Cache { asked: Vec<usize> }

struct Finds<'r, 'h> { re: &'r Meta, cache: Cache, it: Searcher<'h> }

impl Meta {
    fn search(&self, cache: &mut Cache, input: &Input<'_>) -> Option<(usize, usize)> {
        cache.asked.push(input.from);
        let n = self.word.len();
        (input.from..input.text.len()).find(|&i| input.text[i..].starts_with(&self.word)).map(|i| (i, i + n))
    }
    fn finds<'r, 'h>(&'r self, text: &'h [u8]) -> Finds<'r, 'h> {
        Finds { re: self, cache: Cache::default(), it: Searcher { input: Input { text, from: 0 }, last: None } }
    }
}

impl<'h> Searcher<'h> {
    fn advance<F>(&mut self, mut finder: F) -> Option<(usize, usize)>
    where
        F: FnMut(&Input<'_>) -> Result<Option<(usize, usize)>, String>,
    {
        let found = match finder(&self.input) { Ok(m) => m?, Err(e) => panic!("{e}") };
        self.input.from = found.1;
        self.last = Some(found.1);
        Some(found)
    }
}

impl Iterator for Finds<'_, '_> {
    type Item = (usize, usize);
    fn next(&mut self) -> Option<(usize, usize)> {
        let Finds { re, ref mut cache, ref mut it } = *self;
        it.advance(|input| Ok(re.search(cache, input)))
    }
}

fn main() {
    let re = Meta { word: b"ab".to_vec() };
    for t in ["abxabab", "none", ""] {
        let mut it = re.finds(t.as_bytes());
        while let Some((a, b)) = it.next() { println!("{a}..{b}"); }
        println!("{:?} {:?}", it.cache.asked, it.it.last);
        for (a, b) in re.finds(t.as_bytes()) { println!("{}", a + b); }
    }
}
