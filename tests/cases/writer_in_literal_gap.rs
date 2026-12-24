//@ gap: a struct that holds a `&mut` kept where it is not handed back
use std::io::Write;
struct Sink<W> { writer: W }
impl<W: Write> Sink<W> {
    fn put(&mut self) { let _ = self.writer.write_all(b"x"); }
}
fn literal<W: Write>(writer: W) { let mut s = Sink { writer }; s.put(); }
fn main() {
    let mut out = Vec::new();
    literal(&mut out);
    println!("{}", out.len());
}
