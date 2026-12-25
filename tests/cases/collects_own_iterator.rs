// A program's iterator given where the parameter's bound names the item.
#[derive(Clone, Copy, Debug)] struct Span(u32);
struct Down(u32);
impl Iterator for Down { type Item = Span; fn next(&mut self) -> Option<Span> { if self.0 == 0 { return None; } self.0 -= 1; Some(Span(self.0)) } }
fn gather<I: Copy, T: IntoIterator<Item = I>>(spans: T) -> Vec<I> { let v: Vec<I> = spans.into_iter().collect(); v }
fn sorted(mut v: Vec<Span>) -> Vec<Span> { v.sort_by_key(|r| r.0); v }
pub fn run() -> String {
    let given: Vec<Span> = gather(Down(4));
    let some: Vec<Span> = gather(Down(9).skip(2).take(3));
    let back = sorted(vec![Span(3), Span(2), Span(1), Span(0)]);
    format!("{:?} {:?} {:?}", given, some, back)
}
