// A program's iterator listed where the element type is a parameter of the callee: the list is
// filled in a `loop`, which must run to the end.
#[derive(Clone, Copy, Debug)] struct Span(u32);
struct Down(u32);
impl Iterator for Down { type Item = Span; fn next(&mut self) -> Option<Span> { if self.0 == 0 { return None; } self.0 -= 1; Some(Span(self.0)) } }
fn gather<I: Copy, T: IntoIterator<Item = I>>(spans: T) -> Vec<I> { let v: Vec<I> = spans.into_iter().collect(); v }
struct Held<I> { all: Vec<I> }
impl<I> FromIterator<I> for Held<I> { fn from_iter<T: IntoIterator<Item = I>>(items: T) -> Self { Held { all: items.into_iter().collect() } } }
pub fn run() -> String {
    let given: Vec<Span> = gather(Down(4));
    let some: Vec<Span> = gather(Down(9).skip(2).take(3));
    let held: Held<Span> = Down(3).collect();
    format!("{:?} {:?} {:?}", given, some, held.all)
}
