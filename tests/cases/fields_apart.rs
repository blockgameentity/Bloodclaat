//! `next` that takes `self` apart into its fields and gives a closure the ones it changes, while the
//! method of another field runs it.
struct Finder {
    at: usize,
    end: usize,
}

impl Finder {
    fn advance<F: FnMut(usize) -> Result<Option<usize>, String>>(&mut self, mut find: F) -> Option<usize> {
        if self.at >= self.end {
            return None;
        }
        let hit = find(self.at).unwrap()?;
        self.at = hit + 1;
        Some(hit)
    }
}

struct Cache {
    steps: u32,
}

#[derive(Clone, Debug, Default)]
struct Caps {
    spans: Vec<usize>,
}

struct Regex {
    want: Vec<usize>,
}

impl Regex {
    fn search(&self, cache: &mut Cache, from: usize, caps: &mut Caps) {
        cache.steps += 1;
        caps.spans.clear();
        if let Some(x) = self.want.iter().find(|x| **x >= from) {
            caps.spans.push(*x);
            caps.spans.push(cache.steps as usize);
        }
    }
}

struct Matches<'r> {
    re: &'r Regex,
    cache: Cache,
    caps: Caps,
    it: Finder,
}

impl Iterator for Matches<'_> {
    type Item = Caps;
    fn next(&mut self) -> Option<Caps> {
        let Matches { re, ref mut cache, ref mut caps, ref mut it } = *self;
        let _ = it.advance(|from| {
            re.search(cache, from, caps);
            Ok(caps.spans.first().copied())
        });
        if caps.spans.is_empty() { None } else { Some(caps.clone()) }
    }
}

struct Plain<'r> {
    re: &'r Regex,
    cache: Cache,
    it: Finder,
}

impl Plain<'_> {
    fn step(&mut self) -> Option<usize> {
        let Plain { re, ref mut cache, ref mut it } = *self;
        it.advance(|from| {
            cache.steps += 1;
            Ok(re.want.iter().find(|x| **x >= from).copied())
        })
    }
}

struct Counted<T> {
    limit: usize,
    what: T,
    seen: Vec<T>,
    names: Vec<String>,
    it: Finder,
}

impl<T: Clone> Counted<T> {
    fn step(&mut self) -> Option<usize> {
        self.it.advance(|from| {
            self.seen.push(self.what.clone());
            self.names.push(format!("n{from}"));
            Ok(if from < self.limit { Some(from) } else { None })
        })
    }
}

fn main() {
    let re = Regex { want: vec![2, 3, 7] };
    let mut m = Matches { re: &re, cache: Cache { steps: 0 }, caps: Caps::default(), it: Finder { at: 0, end: 9 } };
    while let Some(c) = m.next() {
        println!("{c:?} after {}", m.cache.steps);
    }
    println!("{:?} {}", m.caps, m.cache.steps);
    let mut p = Plain { re: &re, cache: Cache { steps: 10 }, it: Finder { at: 1, end: 9 } };
    while let Some(x) = p.step() {
        println!("{x} after {}", p.cache.steps);
    }
    println!("{}", p.cache.steps);
    let mut c = Counted::<u32> { limit: 3, what: 5, seen: vec![], names: vec![], it: Finder { at: 1, end: 9 } };
    while let Some(x) = c.step() {
        println!("{x} {:?} {:?}", c.seen, c.names);
    }
    println!("{:?} {:?} {}", c.seen, c.names, c.it.at);
}
