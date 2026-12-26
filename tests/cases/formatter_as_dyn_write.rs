//! A formatter, and a text, seen as `&mut dyn fmt::Write` through a `let`, as nu-ansi-term writes its codes.
use std::fmt;

pub trait AnyWrite {
    type Error;
    fn write_fmt(&mut self, args: fmt::Arguments) -> Result<(), Self::Error>;
}

impl<'a> AnyWrite for dyn fmt::Write + 'a {
    type Error = fmt::Error;
    fn write_fmt(&mut self, args: fmt::Arguments) -> Result<(), Self::Error> {
        fmt::Write::write_fmt(self, args)
    }
}

pub struct Style {
    bold: bool,
    color: u8,
}

impl Style {
    fn write_prefix<W: AnyWrite + ?Sized>(&self, f: &mut W) -> Result<(), W::Error> {
        if self.bold {
            write!(f, "<b>")?;
        }
        write!(f, "<{}>", self.color)
    }
}

pub struct Prefix(Style);

impl fmt::Display for Prefix {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let f: &mut dyn fmt::Write = f;
        self.0.write_prefix(f)?;
        write!(f, "!")
    }
}

fn plain(out: &mut dyn fmt::Write, n: u32) -> fmt::Result {
    write!(out, "[{n}]")
}

pub struct Twice(u32);

impl fmt::Display for Twice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        plain(f, self.0)?;
        f.write_str("-")?;
        plain(f, self.0 + 1)
    }
}

pub fn run() -> String {
    let mut text = String::from("t");
    {
        let to: &mut dyn fmt::Write = &mut text;
        plain(to, 7).unwrap();
        plain(to, 8).unwrap();
    }
    plain(&mut text, 9).unwrap();
    format!("{}{} {} {text} {:>4}", Prefix(Style { bold: true, color: 3 }), Prefix(Style { bold: false, color: 4 }), Twice(5), 1)
}
