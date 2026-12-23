use std::fmt::{self, Write};

/// A trait of the program with a method of the same name.
trait Ansi {
    fn write_str(&mut self, s: &str) -> u32;
}

impl Ansi for Limited {
    fn write_str(&mut self, s: &str) -> u32 {
        s.len() as u32
    }
}

fn plain<W: Write>(out: &mut W) -> fmt::Result {
    out.write_str("p")?;
    write!(out, "q")
}

struct Limited {
    text: String,
    room: usize,
}

impl Write for Limited {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if s.len() > self.room {
            return Err(fmt::Error);
        }
        self.room -= s.len();
        self.text.push_str(s);
        Ok(())
    }
}

fn fits(out: &mut Limited, n: u32) -> bool {
    let wrote = write!(out, "n={n};");
    wrote.is_ok()
}

fn pass_on(out: &mut Limited, n: u32) -> fmt::Result {
    write!(out, "<{n}>")?;
    write!(out, "")
}

pub fn run() -> String {
    let mut out = Limited { text: String::new(), room: 9 };
    let a = fits(&mut out, 1);
    let b = fits(&mut out, 1234567);
    let c = pass_on(&mut out, 2).is_ok();
    let d = write!(out, "end{}", 5).is_err();
    let e = Ansi::write_str(&mut out, "four");
    let mut wide = Limited { text: String::new(), room: 9 };
    let f = plain(&mut wide).is_ok();
    format!("{a} {b} {c} {d} {e} {f} {} {}", out.text, wide.text)
}
