// Each crate numbers its items from the start, so a comment is looked for in the file of the item's own crate.
// How two are joined.

fn joined(a: u64, b: u64) -> u64 {
    a * 100 + b
}

struct Pair {
    a: u64,
    b: u64,
}

// Where it starts.

fn main() {
    let pair = Pair { a: notes::N10, b: notes::N79 };
    println!("{} {}", joined(pair.a, pair.b), notes::sum());
}

// What is said of the file, below all items: it would stand over the first.
//@ file-has: main.blood // How two are joined.
//@ file-has: main.blood // Where it starts.
//@ file-lacks: main.blood // The terms of the library
