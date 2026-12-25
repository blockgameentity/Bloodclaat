// A generic type that holds an `Arc` of itself, and its holders with impls of standard traits: each
// is written once per argument, the impls with it.

use std::ops::Deref;
use std::sync::{Arc, Mutex};

trait Reader: Clone {
    fn word(&self, at: usize) -> u32;
}

#[derive(Clone)]
struct Small(u32);

impl Reader for Small {
    fn word(&self, at: usize) -> u32 {
        self.0 + at as u32
    }
}

#[derive(Clone)]
struct Named(String);

impl Reader for Named {
    fn word(&self, at: usize) -> u32 {
        (self.0.len() * (at + 1)) as u32
    }
}

struct Dwarf<R> {
    r: R,
    sup: Option<Arc<Dwarf<R>>>,
}

impl<R: Reader> Dwarf<R> {
    fn sup(&self) -> Option<&Self> {
        self.sup.as_ref().map(Arc::as_ref)
    }

    fn string(&self, at: usize) -> u32 {
        match self.sup() {
            Some(sup) => sup.r.word(at) + 1000,
            None => self.r.word(at),
        }
    }
}

struct UnitRef<'a, R> {
    dwarf: &'a Dwarf<R>,
    unit: usize,
}

impl<'a, R> Clone for UnitRef<'a, R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, R> Copy for UnitRef<'a, R> {}

impl<'a, R> Deref for UnitRef<'a, R> {
    type Target = Dwarf<R>;

    fn deref(&self) -> &Dwarf<R> {
        self.dwarf
    }
}

struct Lines<'a, R> {
    tag: u32,
    seen: Arc<Mutex<Vec<usize>>>,
    unit: UnitRef<'a, R>,
    at: usize,
}

impl<'a, R: Reader> Iterator for Lines<'a, R> {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.at >= self.unit.unit {
            return None;
        }
        self.seen.lock().unwrap().push(self.at);
        self.at += 1;
        Some(self.unit.string(self.at - 1))
    }
}


impl<'a, R> Drop for Lines<'a, R> {
    fn drop(&mut self) {
        println!("lines {} dropped at {}", self.tag, self.at);
    }
}

fn show<R: Reader>(dwarf: &Dwarf<R>, seen: &Arc<Mutex<Vec<usize>>>) {
    let unit = UnitRef { dwarf, unit: 3 };
    let again = unit;
    println!("{} {}", unit.string(0), again.r.word(5));
    let mut lines = Lines { tag: 1, seen: seen.clone(), unit, at: 0 };
    while let Some(line) = lines.next() {
        println!("line {line}");
    }
    let mut rest = Lines { tag: 2, seen: seen.clone(), unit: again, at: 1 };
    let mut total = 0;
    while let Some(value) = rest.next() {
        total += value;
    }
    println!("{total}");
}

fn main() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sup = Arc::new(Dwarf { r: Small(7), sup: None });
    show(&Dwarf { r: Small(1), sup: None }, &seen);
    show(&Dwarf { r: Small(2), sup: Some(sup.clone()) }, &seen);
    let name = Dwarf { r: Named(String::from("ab")), sup: None };
    show(&name, &seen);
    println!("{} {:?}", sup.r.word(0), seen.lock().unwrap());
}
