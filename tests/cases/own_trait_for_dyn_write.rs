// A trait of the program's for `dyn io::Write`, as nu-ansi-term's AnyWrite: writing needs effects, which
// takes the method out of its trait.
use std::fmt;

trait AnyWrite {
    type Error;
    fn write_fmt(&mut self, args: fmt::Arguments) -> Result<(), Self::Error>;
}

impl<'a> AnyWrite for dyn std::io::Write + 'a {
    type Error = std::io::Error;
    fn write_fmt(&mut self, args: fmt::Arguments) -> Result<(), Self::Error> {
        std::io::Write::write_fmt(self, args)
    }
}

fn main() {
    let mut out = std::io::stdout();
    let to_out: &mut dyn std::io::Write = &mut out;
    AnyWrite::write_fmt(to_out, format_args!("b {}\n", 2)).unwrap();
}
