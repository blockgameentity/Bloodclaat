use std::io::Write;
struct Sink<W> { writer: W, lines: u32 }
impl<W: Write> Sink<W> {
    fn new(writer: W) -> Self { Sink { writer, lines: 0 } }
    fn put(&mut self, text: &str) { let _ = self.writer.write_all(text.as_bytes()); self.lines += 1; }
}
fn to_writer<W: Write>(writer: W) -> u32 {
    let mut sink = Sink::new(writer);
    sink.put("a");
    sink.put("b");
    sink.lines
}
fn main() {
    let mut out = Vec::new();
    let n = to_writer(&mut out);
    println!("{} {}", n, String::from_utf8(out).unwrap());
}
