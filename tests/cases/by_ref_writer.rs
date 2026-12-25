//! `Write::by_ref` of a writer, as crossterm's `execute!` uses it.
use std::io::Write;

fn put(mut out: impl Write) -> std::io::Result<()> {
    write!(out.by_ref(), "[in]")?;
    out.by_ref().write_all(b"two")?;
    out.flush()
}

struct Screen {
    out: Vec<u8>,
}

impl Screen {
    fn draw(&mut self) -> std::io::Result<()> {
        write!(self.out.by_ref(), "d{}", 1)?;
        put(&mut self.out)?;
        self.out.by_ref().flush()
    }
}

pub fn run() -> String {
    let mut s = Screen { out: Vec::new() };
    s.draw().unwrap();
    let mut v = Vec::new();
    v.by_ref().write_all(b"x").unwrap();
    put(v.by_ref()).unwrap();
    format!("{} {}", String::from_utf8(s.out).unwrap(), String::from_utf8(v).unwrap())
}
