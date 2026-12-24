//@ gap: BufRead::lines
// A reader's `lines` answers a type named as a string's `lines` does, and was held as a list of a
// string's pieces: the value was asked for again to list it, without end.
use std::io::BufRead;

fn main() {
    let text = "a\nbb\n";
    let mut count = 0;
    for line in std::io::Cursor::new(text).lines() {
        count += line.map(|l| l.len()).unwrap_or(0);
    }
    println!("{count}");
}
