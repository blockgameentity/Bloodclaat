// A trait with two impls for `&str`, one over itself and one over a mark, as winnow's `Offset`, where
// a generic impl asks `I: Offset<I>` of the text.
pub trait Offset<Start = Self> {
    fn offset_from(&self, start: &Start) -> usize;
}

#[derive(Clone, Copy)]
pub struct Mark(usize);

impl Offset for &str {
    fn offset_from(&self, start: &Self) -> usize {
        start.len() - self.len()
    }
}

impl<'a> Offset<Mark> for &'a str {
    fn offset_from(&self, start: &Mark) -> usize {
        self.len() + start.0
    }
}

pub trait Location {
    fn at(&self) -> usize;
}

pub struct Located<I> {
    start: I,
    now: I,
}

impl<I: Clone + Offset> Location for Located<I> {
    fn at(&self) -> usize {
        self.now.offset_from(&self.start)
    }
}

pub fn run() -> String {
    let text = "key = value";
    let tail = &text[6..];
    let located = Located { start: text, now: tail };
    format!("{} {} {}", located.at(), tail.offset_from(&text), text.offset_from(&Mark(2)))
}

fn main() {
    println!("{}", run());
}
