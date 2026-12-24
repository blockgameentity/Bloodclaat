// The owner of a held `&mut` read first in the arguments of `println!` and `write!`, right after the
// holder's last use: the value is back before the statement.
use std::fmt::Write;

struct Count {
    seen: Vec<u32>,
}

struct Holder<'a> {
    count: &'a mut Count,
    added: u32,
}

impl Holder<'_> {
    fn add(&mut self, x: u32) {
        self.count.seen.push(x);
        self.added += 1;
    }
}

fn main() {
    let mut count = Count { seen: Vec::new() };
    let mut holder = Holder { count: &mut count, added: 0 };
    holder.add(3);
    holder.add(4);
    println!("{}", holder.added);
    println!("{:?}", count.seen);
    let mut again = Holder { count: &mut count, added: 0 };
    again.add(5);
    let mut text = String::new();
    write!(text, "{}", again.added).unwrap();
    writeln!(text, " {}", count.seen.len()).unwrap();
    print!("{text}");
    let mut last = Holder { count: &mut count, added: 0 };
    last.add(6);
    println!("{} {}", last.added, "then");
    println!("{n}: {:?}", count.seen, n = count.seen.len());
}
