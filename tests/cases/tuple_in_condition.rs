//! A tuple written where it is matched, in a condition: every element is evaluated, in order.
struct Counter {
    calls: u32,
}

impl Counter {
    fn next(&mut self, value: u32) -> Option<u32> {
        self.calls += 1;
        println!("next {value} {}", self.calls);
        (value > 1).then_some(value + self.calls)
    }
}

fn quoted(quote: char, c: char) -> bool {
    matches!((quote, c), ('\'', '"') | ('"', '\''))
}

fn main() {
    println!("{} {} {}", quoted('\'', '"'), quoted('"', '"'), quoted('"', '\''));
    let mut counter = Counter { calls: 0 };
    for (a, b) in [(2, 3), (0, 4), (5, 0)] {
        if let (Some(x), Some(y)) = (counter.next(a), counter.next(b)) {
            println!("both {x} {y}");
        } else {
            println!("not both");
        }
    }
    let name = Some("x");
    let count = 3u32;
    if let (Some(n), 3) = (name, count) && n.len() == 1 {
        println!("named {n}");
    }
    let mut at = 0u32;
    while let (true, Some(v)) = (at < 9, counter.next(at + 2)) {
        at += v;
    }
    println!("{at} {}", counter.calls);
}
