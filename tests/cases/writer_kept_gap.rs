// A writer of a type parameter, given by `&mut`, moved into a struct that is consumed: what is written
// would not come back, so it is named.
//@ gap: a struct that holds a `&mut` kept where it is not handed back

use std::fmt::Write;

struct Writer<W> {
    wtr: W,
}

impl<W: Write> Writer<W> {
    fn finish(mut self) -> std::fmt::Result {
        self.wtr.write_str("done")
    }
}

fn print<W: Write>(wtr: W) -> std::fmt::Result {
    let w = Writer { wtr };
    w.finish()
}

fn main() {
    let mut s = String::new();
    let _ = print(&mut s);
    println!("{s}");
}
