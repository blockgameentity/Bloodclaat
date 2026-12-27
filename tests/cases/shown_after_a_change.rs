//! What an earlier argument of a formatting macro changes is seen by a later one that is shown.
use std::fmt::{self, Write};

#[derive(Default)]
struct Own {
    items: Vec<u32>,
}

impl fmt::Debug for Own {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.items.iter()).finish()
    }
}

impl fmt::Display for Own {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}>", self.items.len())
    }
}

#[derive(Debug, Default)]
struct Plain {
    items: Vec<u32>,
}

impl Own {
    fn put(&mut self, x: u32) -> Option<u32> {
        let had = self.items.last().copied();
        self.items.push(x);
        had
    }
}

impl Plain {
    fn put(&mut self, x: u32) -> Option<u32> {
        let had = self.items.last().copied();
        self.items.push(x);
        had
    }
}

fn through(own: &mut Own) {
    println!("{:?} {:?} {}", own.put(20), own, own);
}

/// Only lent, so nothing here changes it.
fn lent(own: &Own, held: Option<&Own>) -> String {
    format!("{} {:?} {:?} {}", own.items.len(), own, held, own.items.iter().sum::<u32>())
}

fn main() {
    let mut own = Own::default();
    let mut plain = Plain::default();
    println!("{:?} {:?}", own.put(1), own);
    println!("{:?} {:?}", plain.put(1), plain);
    println!("{} {:?} {:?} {}", own.items.len(), own.put(2), own, own);
    println!("{:?} {:?} {:?} {}", own.put(3), plain.put(2), plain, own);
    println!("{1:?} {0:?} {1}", own.put(4), own);

    let text = format!("{:?} {:?}", own.put(5), own);
    println!("{text}");
    let mut out = String::new();
    write!(out, "{:?} {:?}", own.put(6), own).unwrap();
    writeln!(out, " {:?} {}", own.put(7), own).unwrap();
    print!("{out}");
    through(&mut own);
    println!("{}", lent(&own, Some(&own)));

    assert_eq!(own.items.len(), 8, "{:?} {:?}", own.put(8), own);
    if own.items.len() != 8 {
        panic!("{:?} {:?} {}", own.put(10), own, own);
    }
    // Ends the program, so it stands last.
    assert_eq!(own.items.len(), 9, "{:?} {:?} {}", own.put(11), own, own);
}
