// `deref` answers what either arm holds, one a borrow and one a value of its own, as png's `ChunkOutput`.
use std::ops::Deref;
struct Writer<W> { out: W, chunks: u32 }
enum Output<'a, W> { Borrowed(&'a Writer<W>), Owned(Writer<W>) }
impl<W> Deref for Output<'_, W> {
    type Target = Writer<W>;
    fn deref(&self) -> &Writer<W> { match self { Output::Borrowed(writer) => writer, Output::Owned(writer) => writer } }
}
fn count<W>(output: &Output<'_, W>) -> u32 { output.chunks }

fn main() {
    let writer = Writer { out: vec![1u8, 9], chunks: 4 };
    let lent = Output::Borrowed(&writer);
    println!("{} {:?}", count(&lent), lent.out);
    let own = Output::Owned(Writer { out: String::from("xy"), chunks: 0 });
    println!("{} {}", count(&own), own.out);
    println!("{} {:?}", writer.chunks, writer.out);
}
