// A string's iterators kept in fields and handed to functions, which remember how far they got.
use std::str::{CharIndices, Chars};

struct Flags<'a> {
    at: CharIndices<'a>,
    all: Chars<'a>,
}

impl<'a> Flags<'a> {
    fn one(&mut self) -> Option<(usize, char)> {
        self.at.next()
    }

    fn rest(&self) -> &'a str {
        self.at.as_str()
    }

    fn drain(&mut self) -> String {
        let mut out = String::new();
        while let Some(c) = self.all.next() {
            out.push(c);
            if c == 'b' {
                break;
            }
        }
        out
    }

    fn count(self) -> usize {
        self.all.count()
    }
}

fn step(it: &mut Chars) -> char {
    it.next().unwrap_or('-')
}

fn made(s: &str) -> Chars<'_> {
    s.chars()
}

fn main() {
    let text = String::from("aébcd");
    let mut f = Flags { at: text.char_indices(), all: text.chars() };
    println!("{:?} {:?}", f.one(), f.one());
    println!("{}", f.rest());
    println!("{} {}", f.drain(), f.all.as_str());
    let mut it = made(&text);
    println!("{} {} {}", step(&mut it), step(&mut it), it.as_str());
    for c in made("xy") {
        print!("{c};");
    }
    println!("{}", made("xyz").count());
    println!("{}", f.count());
}
