// A writer with a write_char of its own, given where only fmt::Write is known, and functions inside
// a method that take `impl Write`.
use std::fmt::{self, Write};

struct Loud {
    text: String,
    chars: u32,
}

impl Write for Loud {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.text.push_str(s);
        Ok(())
    }
    fn write_char(&mut self, c: char) -> fmt::Result {
        self.chars += 1;
        self.text.push(c.to_ascii_uppercase());
        Ok(())
    }
}

fn dashed(w: &mut (impl Write + ?Sized), s: &str) -> fmt::Result {
    for c in s.chars() {
        w.write_char(c)?;
        w.write_char('-')?;
    }
    w.write_str("end")
}

struct Date {
    year: i32,
    day: u8,
}

impl Date {
    fn write_to(&self, w: &mut (impl Write + ?Sized)) -> fmt::Result {
        fn write_two(w: &mut (impl Write + ?Sized), v: u8) -> fmt::Result {
            w.write_char((b'0' + v / 10) as char)?;
            w.write_char((b'0' + v % 10) as char)
        }
        #[inline]
        fn write_n(
            w: &mut (impl Write + ?Sized),
            n: usize,
            v: i64,
            signed: bool,
        ) -> fmt::Result {
            if signed {
                write!(w, "{:+01$}", v, n + 1)
            } else {
                write!(w, "{v:0n$}")
            }
        }
        write_n(w, 4, self.year as i64, self.year > 9999)?;
        w.write_char('t')?;
        write_two(w, self.day)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut result = String::new();
        self.write_to(&mut result)?;
        f.pad(&result)
    }
}

fn main() {
    let mut loud = Loud { text: String::new(), chars: 0 };
    dashed(&mut loud, "abc").unwrap();
    println!("{} {}", loud.text, loud.chars);
    let mut s = String::new();
    dashed(&mut s, "abc").unwrap();
    println!("{s}");
    let day = Date { year: 2026, day: 7 };
    println!("{day}|{day:>10}|{}", Date { year: 12026, day: 31 });
    day.write_to(&mut loud).unwrap();
    println!("{} {}", loud.text, loud.chars);
}
