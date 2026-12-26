//! A chain of steps on a value made on the spot whose last step takes `&mut self` too and answers something else, as h2's
//! `debug_flags(f, bits).flag_if(..).finish()`; the value lends the formatter.
use std::fmt;

pub struct Flags(u8);

pub struct Shown<'a, 'f: 'a> {
    fmt: &'a mut fmt::Formatter<'f>,
    result: fmt::Result,
    started: bool,
}

fn shown<'a, 'f: 'a>(fmt: &'a mut fmt::Formatter<'f>, bits: u8) -> Shown<'a, 'f> {
    let result = write!(fmt, "({:#x}", bits);
    Shown { fmt, result, started: false }
}

impl<'a, 'f: 'a> Shown<'a, 'f> {
    fn flag_if(&mut self, on: bool, name: &str) -> &mut Self {
        if on && self.result.is_ok() {
            let before = if self.started { " | " } else { ": " };
            self.started = true;
            self.result = write!(self.fmt, "{}{}", before, name);
        }
        self
    }

    fn finish(&mut self) -> fmt::Result {
        self.result?;
        write!(self.fmt, ")")
    }
}

impl fmt::Debug for Flags {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        shown(fmt, self.0).flag_if(self.0 & 1 == 1, "END").flag_if(self.0 & 8 == 8, "PADDED").finish()
    }
}

#[derive(Default)]
pub struct Sum {
    all: Vec<u32>,
}

impl Sum {
    fn add(&mut self, n: u32) -> &mut Self {
        self.all.push(n);
        self
    }
    fn total(&mut self) -> u32 {
        self.all.drain(..).sum()
    }
}

fn main() {
    println!("{:?} {:?} {:?}", Flags(9), Flags(1), Flags(0));
    println!("{}", Sum::default().add(2).add(3).total());
    let n = Sum::default().add(4).total() + 1;
    println!("{n}");
}
