//! `write!(w, "{}", c)` of a `char` is one `write_char` of the writer, which may be its own and write something else.
use std::fmt::{self, Write};

#[derive(Default)]
struct Counted {
    text: String,
    chars: u32,
    texts: u32,
}

impl Write for Counted {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.texts += 1;
        self.text.push_str(s);
        Ok(())
    }

    fn write_char(&mut self, c: char) -> fmt::Result {
        self.chars += 1;
        if c == '!' {
            return Err(fmt::Error);
        }
        self.text.push('<');
        self.text.push(c);
        self.text.push('>');
        Ok(())
    }
}

fn pair<W: Write>(w: &mut W, a: char, b: &char) -> fmt::Result {
    write!(w, "{a}-{}{}|", b, 12)
}

fn main() {
    let mut w = Counted::default();
    let c = 'x';
    let first = write!(w, "a{}b{}", c, c).is_ok();
    println!("{first} {} {} {}", w.text, w.chars, w.texts);
    let second = pair(&mut w, 'p', &'q').is_ok();
    println!("{second} {} {} {}", w.text, w.chars, w.texts);
    let bang = '!';
    let third = write!(w, "{}after", bang).is_ok();
    println!("{third} {} {} {}", w.text, w.chars, w.texts);
    let mut plain = String::new();
    println!("{}", pair(&mut plain, 'p', &'q').is_ok());
    println!("{plain}");
}
