// `fmt::Write` through generic functions, with a writer of the program and a `String`.
use std::fmt::{self, Write};

struct Upper {
    out: String,
}

impl Write for Upper {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.out.push_str(&s.to_uppercase());
        Ok(())
    }
}

fn emit<W: Write>(w: &mut W, n: u32) -> fmt::Result {
    w.write_str("n=")?;
    write!(w, "{}", n)?;
    w.write_char('!')?;
    Ok(())
}

fn imp(w: &mut impl Write) -> fmt::Result {
    writeln!(w, "impl {}", 1)
}

fn main() {
    let mut u = Upper { out: String::new() };
    emit(&mut u, 3).unwrap();
    imp(&mut u).unwrap();
    u.write_char('z').unwrap();
    println!("{}", u.out);
    let mut s = String::new();
    emit(&mut s, 4).unwrap();
    imp(&mut s).unwrap();
    println!("{}", s);
}
