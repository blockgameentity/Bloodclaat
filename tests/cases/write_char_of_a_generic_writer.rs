//! A writer over any other writer whose `write_str` goes through its own `write_char`, as writeable's
//! `ReplaceWriter`: that one is called, and not `write_str` with the one character, which would never end.
use std::fmt::{self, Write};

struct Upper<'a, W, C> {
    inner: W,
    mark: &'a C,
    seen: u32,
}

impl<W: Write, C: fmt::Display> Write for Upper<'_, W, C> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            self.write_char(c)?;
        }
        Ok(())
    }

    fn write_char(&mut self, c: char) -> fmt::Result {
        self.seen += 1;
        if c == '!' {
            return Err(fmt::Error);
        }
        if c == ' ' {
            return write!(self.inner, "{}", self.mark);
        }
        self.inner.write_char(c.to_ascii_uppercase())
    }
}

struct Counted<W> {
    inner: W,
    chars: u32,
    texts: u32,
}

impl<W: Write> Counted<W> {
    fn both(&mut self, c: char) -> fmt::Result {
        self.write_char(c)?;
        self.write_str("ab")
    }
}

impl<W: Write> Write for Counted<W> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.texts += 1;
        self.inner.write_str(s)
    }

    fn write_char(&mut self, c: char) -> fmt::Result {
        self.chars += 1;
        self.inner.write_char(c)
    }
}

fn main() {
    let mark = String::from("<>");
    let mut upper = Upper { inner: String::new(), mark: &mark, seen: 0 };
    let first = upper.write_str("one two").is_ok();
    let second = upper.write_str("three!four").is_ok();
    println!("{first} {second} {} {}", upper.seen, upper.inner);
    let mut counted = Counted { inner: String::new(), chars: 0, texts: 0 };
    counted.both('x').unwrap();
    write!(counted, "{}-{}", 1, "y").unwrap();
    counted.write_char('z').unwrap();
    println!("{} {} {}", counted.chars, counted.texts, counted.inner);
}
