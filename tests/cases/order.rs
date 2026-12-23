//! Every step prints, so a step that runs twice, late or not at all shows.
use std::fmt::Write;

struct Log {
    text: String,
}

impl Log {
    fn say(&mut self, what: &str, n: usize) -> usize {
        writeln!(self.text, "{what} {n}").unwrap();
        n
    }

    fn maybe(&mut self, n: usize) -> Option<usize> {
        writeln!(self.text, "maybe {n}").unwrap();
        if n > 1 { Some(n) } else { None }
    }

    fn fallible(&mut self, n: usize) -> Result<usize, String> {
        writeln!(self.text, "fallible {n}").unwrap();
        if n > 1 { Ok(n) } else { Err(format!("small {n}")) }
    }
}

fn assignments(l: &mut Log) {
    let mut own = 5u32;
    own ^= { own = own.wrapping_mul(3); own };
    own += { own += 1; own * 2 };
    writeln!(l.text, "own {own}").unwrap();
    let mut v = [10, 20, 30, 40];
    v[l.say("index", 1)] = l.say("value", 5);
    v[l.say("index", 2)] += l.say("value", 6);
    v[l.say("index", 3)] <<= l.say("count", 1);
    let mut i = 0;
    v[i] = {
        i += 1;
        i + 100
    };
    let mut grid = [[0; 2]; 2];
    grid[l.say("row", 1)][l.say("column", 0)] = l.say("value", 7);
    let mut list = vec![1, 2, 3];
    list[l.say("index", 0)] = l.say("value", 8);
    let mut words = vec![String::from("a"), String::from("b")];
    words[l.say("index", 1)] = format!("{}!", l.say("word", 9));
    writeln!(l.text, "{v:?} {i} {grid:?} {list:?} {words:?}").unwrap();
}

fn scrutinees(l: &mut Log) {
    match l.maybe(2) {
        Some(n) => {
            l.say("some", n);
        }
        None => {
            l.say("none", 0);
        }
    }
    if let Some(n) = l.maybe(3) {
        l.say("if", n);
    }
    let Some(n) = l.maybe(4) else { return };
    l.say("else", n);
    let mut left = 3;
    while let Some(n) = l.maybe(left) {
        left -= 1;
        l.say("while", n);
    }
}

fn combinators(l: &mut Log) {
    let a = l.maybe(5).map(|n| n + 1);
    let b = l.maybe(1).unwrap_or(7);
    let c = l.maybe(6).filter(|_| false);
    let d = l.fallible(1).unwrap_or(3);
    let e = l.fallible(4).map(|n| n * 2).ok();
    let f = l.maybe(1).or(Some(4));
    writeln!(l.text, "{a:?} {b} {c:?} {d} {e:?} {f:?}").unwrap();
}

fn loops(l: &mut Log) {
    let mut total = 0;
    for i in l.say("from", 1)..l.say("to", 4) {
        total += i;
    }
    let items = [1, 2, 3, 4, 5];
    for pair in items.chunks(l.say("size", 2)) {
        total += pair.len();
    }
    for x in items.iter().skip(l.say("skip", 1)).take(l.say("take", 2)) {
        total += x;
    }
    writeln!(l.text, "{total}").unwrap();
}

pub fn run() -> String {
    let mut l = Log { text: String::new() };
    assignments(&mut l);
    scrutinees(&mut l);
    combinators(&mut l);
    loops(&mut l);
    l.text
}
