// anstream's streams written through `Box<dyn Write>` alone, as clap prints: what is no terminal loses its
// escape codes, also one cut in two by a write, and a stream told to keep them keeps them.
//@ gaps-in: anstream
//@ gaps-in: anstyle
//@ gaps-in: utf8parse
//@ gaps-in: anstyle-parse
//@ gaps-in: colorchoice
use anstream::{AutoStream, ColorChoice};
use std::io::Write;

fn open(choice: ColorChoice) -> Box<dyn Write> {
    Box::new(AutoStream::new(std::io::stdout().lock(), choice))
}

fn main() {
    for choice in [ColorChoice::Never, ColorChoice::Auto, ColorChoice::Always, ColorChoice::AlwaysAnsi] {
        let mut out = open(choice);
        out.write_all(b"one \x1b[1mtwo\x1b[0m three \x1b[3").unwrap();
        out.write_all("1mfour\x1b[0m caf\u{e9} \u{1f600}\n".as_bytes()).unwrap();
        out.flush().unwrap();
    }
    let mut out: Box<dyn Write> = Box::new(AutoStream::new(std::io::stderr().lock(), ColorChoice::Never));
    out.write_all(b"to stderr\n").unwrap();
}
