use std::fmt::{self, Write};

struct Out<'a> {
    out: &'a mut dyn fmt::Write,
    loud: bool,
}

impl<'a> Out<'a> {
    fn new(out: &'a mut impl fmt::Write) -> Self {
        Self {
            out: out as &mut dyn fmt::Write,
            loud: true,
        }
    }

    fn by_ref(&mut self) -> Out<'_> {
        let loud = !self.loud;
        Out {
            out: self as &mut dyn fmt::Write,
            loud,
        }
    }
}

impl fmt::Write for Out<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.out.write_str(s)
    }
}

fn say(mut w: Out<'_>, n: u32) -> fmt::Result {
    w.write_str(if w.loud { "N=" } else { "n=" })?;
    write!(w, "{};", n)
}

fn fill() -> String {
    let mut buf = String::new();
    let mut w = Out::new(&mut buf);
    let _ = say(w.by_ref(), 1);
    let _ = w.write_str("|");
    let _ = say(w, 2);
    let filled = buf;
    filled
}

fn main() {
    println!("{}", fill());
    for n in 0..2 {
        match said(n) {
            Said::Nothing => println!("nothing"),
            Said::Twice(a, b) => println!("{a} {b}"),
        }
    }
}

/// Its first variant holds nothing, and another more than one field.
enum Said {
    Nothing,
    Twice(u32, u32),
}

fn said(n: u32) -> Said {
    if n == 0 {
        Said::Nothing
    } else {
        Said::Twice(n, n + 1)
    }
}
