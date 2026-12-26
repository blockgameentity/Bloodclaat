//! A `fmt::Write` whose `write_char` writes by a raw pointer, as arrayvec's `ArrayString`: what needs effects is
//! no method of the trait here, and is called by the type.
//@ gap: effects in a trait method
use std::fmt::{self, Write};

struct Short {
    bytes: [u8; 6],
    len: usize,
}

impl Short {
    fn push(&mut self, c: char) -> Result<(), char> {
        if self.len == self.bytes.len() || !c.is_ascii() {
            return Err(c);
        }
        unsafe { self.bytes.as_mut_ptr().add(self.len).write(c as u8) };
        self.len += 1;
        Ok(())
    }
}

impl Write for Short {
    fn write_char(&mut self, c: char) -> fmt::Result {
        self.push(c).map_err(|_| fmt::Error)
    }

    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            self.push(c).map_err(|_| fmt::Error)?;
        }
        Ok(())
    }
}

pub fn run() -> String {
    let mut short = Short { bytes: [0; 6], len: 0 };
    let mut out = String::new();
    for c in "abcd\u{e9}efg".chars() {
        out.push_str(if short.write_char(c).is_ok() { "+" } else { "-" });
    }
    format!("{out} {:?}", &short.bytes[..short.len])
}
