//! A writer with its own `write_fmt` behind a `dyn io::Write`, as anstream's `AutoStream`.

use std::fmt::Arguments;
use std::io::Write;

struct Loud {
    out: Vec<u8>,
}

impl Write for Loud {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.out.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }

    fn write_fmt(&mut self, args: Arguments<'_>) -> std::io::Result<()> {
        let text = format!("<{args}>");
        self.out.extend_from_slice(text.as_bytes());
        Ok(())
    }
}

fn say(w: &mut dyn Write, name: &str) {
    write!(w, "hello {name}").unwrap();
}

pub fn run() -> String {
    let mut loud = Loud { out: Vec::new() };
    say(&mut loud, "there");
    String::from_utf8(loud.out).unwrap()
}
