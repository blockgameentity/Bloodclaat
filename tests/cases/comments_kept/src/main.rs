// Comments where a statement by itself does not ask for them: first in a branch, in a chain of calls, over an arm with a guard,
// between items and on the fields of a variant.
//@ file-has: main.blood // First in the branch that is taken.
//@ file-has: main.blood // And goes on here.
//@ file-has: main.blood // First in a branch in a loop.
//@ file-has: main.blood // In a chain of calls.
//@ file-has: main.blood // Over an arm with a guard.
//@ file-has: main.blood // Over an arm that makes a struct.
//@ file-has: main.blood // A paragraph of its own.
//@ file-has: main.blood // --- shapes
//@ file-has: main.blood // --- what is done with them
//@ file-has: main.blood /// How far it reaches.
//@ file-has: main.blood // Said in a closure.
//@ file-has: main.blood // A closure of one expression.
//@ file-lacks: main.blood // Of a function that is not written.
use std::collections::BTreeMap;

// --- shapes

/// What can be drawn.
#[derive(Clone, Debug)]
enum Shape {
    Circle {
        /// How far it reaches.
        radius: u32,
        filled: bool,
    },
    Line(u32),
}

#[derive(Clone, Copy, Debug)]
struct Seen {
    size: u32,
    twice: bool,
}

// Of a function that is not written.
#[cfg(any())]
fn unused() {}

// --- what is done with them

fn size(of: Option<&Shape>, wide: bool) -> u32 {
    match of {
        Some(Shape::Circle { radius, filled: true }) => radius * 2,
        // Over an arm with a guard.
        Some(Shape::Circle { radius, .. }) if wide => radius + 1,
        Some(Shape::Circle { radius, .. }) => *radius,
        Some(Shape::Line(n)) => *n,
        None => 0,
    }
}

fn seen(last: Option<Seen>, now: Seen) -> Seen {
    let next = match last {
        None => now,
        // Over an arm that makes a struct.
        //
        // A paragraph of its own.
        Some(p) => Seen {
            size: p.size + now.size,
            twice: true,
        },
    };
    next
}

fn code(name: &str, known: &BTreeMap<String, u32>) -> u32 {
    let at = if name == "me" {
        1
    } else {
        let first = known.get(name).copied().unwrap_or(0);
        if first == 0 {
            first
        } else {
            // First in the branch that is taken.
            // And goes on here.
            eprintln!("asked for {name}");
            known.get("me").copied().unwrap_or(first)
        }
    };
    at
}

fn waits(mut left: u32) -> String {
    let mut turns = 0;
    let said = loop {
        turns += 1;
        left = left.saturating_sub(3);
        if left == 0 && turns > 1 {
            // First in a branch in a loop.
            println!("done waiting");
            break format!("{turns} turns");
        }
    };
    said
}

fn main() {
    let shapes = [Shape::Circle { radius: 4, filled: true }, Shape::Circle { radius: 5, filled: false }, Shape::Line(7)];
    for s in &shapes {
        println!("{:?} {} {}", s, size(Some(s), true), size(Some(s), false));
    }
    println!("{}", size(None, true));
    let one = Seen { size: 2, twice: false };
    println!("{:?} {:?}", seen(None, one), seen(Some(one), one));
    let known: BTreeMap<String, u32> = [("me".to_owned(), 8), ("you".to_owned(), 9)].into();
    println!("{} {} {}", code("me", &known), code("you", &known), code("them", &known));
    println!("{}", waits(7));
    let total: u32 = shapes
        .iter()
        .map(|s| size(Some(s), false))
        // In a chain of calls.
        .filter(|n| *n > 5)
        .sum();
    println!("{total}");
    if shapes.iter().any(|s| {
        // A closure of one expression.
        size(Some(s), true) > 7
    }) {
        println!("one is wide");
    }
    let longest = shapes.iter().max_by_key(|s| {
        // Said in a closure.
        let n = size(Some(s), true);
        n * 2
    });
    println!("{longest:?}");
}
