trait Close { fn close(self) -> usize; }
trait Finish { fn finish(self) -> usize; }
struct Seq<'a> { held: &'a [u8], extra: usize }
impl<'a> Close for Seq<'a> {
    fn close(self) -> usize { self.held.len() + self.extra }
}
impl<'a> Finish for Seq<'a> {
    fn finish(self) -> usize { Close::close(self) }
}
fn end<T: Finish>(t: T) -> usize { t.finish() }
fn main() {
    let out = vec![1u8, 2];
    let n = Seq { held: &out, extra: 1 }.finish();
    let s = Seq { held: &out, extra: 5 };
    println!("{} {}", n, end(s));
}
