// What stands in for nothing, and a condition on what is held, as Blood asks them itself; and those that must stay a match: a value
// that is worked out, one lent on, one that runs code only where nothing is held, and a condition of several steps.
//@ file-has: main.blood .unwrap_or(0u32)
//@ file-has: main.blood .unwrap_or("none")
//@ file-has: main.blood .unwrap_or(false)
//@ file-has: main.blood .unwrap_or("nobody")
//@ file-has: main.blood .unwrap_or(code)
//@ file-has: main.blood is .Ok(n) &&
//@ file-has: main.blood is .Some(n) &&
use std::cell::Cell;
use std::collections::BTreeMap;

fn number(s: &str) -> Result<u32, std::num::ParseIntError> {
    s.trim().parse::<u32>()
}

fn known(all: &BTreeMap<String, u32>, name: &str) -> Option<u32> {
    all.get(name).copied()
}

fn named(n: u32) -> Option<String> {
    if n > 2 { Some(format!("n{n}")) } else { None }
}

fn truth(n: u32) -> Option<bool> {
    if n > 1 { Some(n > 3) } else { None }
}

fn plain(all: &BTreeMap<String, u32>, s: &str) -> (u32, u32, String, bool) {
    let n = number(s).unwrap_or(0);
    (n, known(all, s).unwrap_or(0), named(n).unwrap_or("none".to_owned()), truth(n).unwrap_or(false))
}

fn asked(all: &BTreeMap<String, u32>, s: &str) -> (bool, bool, bool) {
    let good = number(s).is_ok_and(|n| n > 2);
    let either = known(all, s).is_some_and(|n| n > 7 || n == 1);
    let both = !number(s).is_ok_and(|n| n % 2 == 0) && !either;
    (good, either, both)
}

fn counted(count: &Cell<u32>, n: Option<u32>) -> u32 {
    let mut bump = || {
        count.set(count.get() + 1);
        count.get()
    };
    let first = n.unwrap_or_else(&mut bump);
    first + n.unwrap_or(bump())
}

fn named_else(n: u32) -> (String, u32) {
    (named(n).unwrap_or_else(|| "nobody".into()), number(if n > 1 { "7" } else { "seven" }).unwrap_or_else(|_| 1))
}

// A number held here that asking does not touch, and one that it does: the other value is read after it.
fn held(s: &str, mut code: u32) -> (u32, u32) {
    let first = number(s).unwrap_or(code);
    let mut step = |s: &str| {
        code += 10;
        number(s)
    };
    let _ = step(s);
    let then = step(s).unwrap_or(code);
    (first, then)
}

fn lent<'a>(all: &'a BTreeMap<String, String>, name: &str) -> &'a str {
    all.get(name).map(|s| s.as_str()).unwrap_or("nobody")
}

fn stepped(count: &Cell<u32>, n: Option<u32>) -> bool {
    n.is_some_and(|n| {
        count.set(count.get() + n);
        let twice = n * 2;
        twice > 5
    })
}

fn main() {
    let all = BTreeMap::from([("1".to_owned(), 1), ("4".to_owned(), 7), ("9".to_owned(), 8)]);
    for s in ["1", "4", " 9 ", "9", "x", ""] {
        println!("{s:?} {:?} {:?}", plain(&all, s), asked(&all, s));
    }
    println!("{:?} {:?}", named_else(1), named_else(5));
    println!("{:?} {:?}", held("5", 3), held("x", 3));
    let count = Cell::new(0);
    for n in [None, Some(2), Some(3)] {
        println!("{} {} {}", counted(&count, n), stepped(&count, n), count.get());
    }
    let who = BTreeMap::from([("a".to_owned(), "ann".to_owned())]);
    println!("{} {}", lent(&who, "a"), lent(&who, "b"));
}
