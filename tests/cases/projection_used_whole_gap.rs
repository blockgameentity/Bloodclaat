//@ gap: whole: expression: a pinned projection used other than by its fields
//@ gap: by_name: function value
// A function that takes a pinned value apart is not written, so a call that is not read as its fields
// is named, also in a function that says nothing of `Pin`, and so is the function handed on by name.
use std::pin::Pin;

pub struct Pair {
    left: u32,
    right: String,
}

pub struct Parts<'a> {
    left: Pin<&'a mut u32>,
    right: &'a mut String,
}

impl Pair {
    fn parts(self: Pin<&mut Self>) -> Parts<'_> {
        unsafe {
            let Self { left, right } = self.get_unchecked_mut();
            Parts { left: Pin::new_unchecked(left), right }
        }
    }
}

fn shown(parts: Parts<'_>) -> String {
    format!("{} {}", parts.left, parts.right)
}

fn whole(pair: &mut Pair) -> String {
    shown(Pin::new(pair).parts())
}

fn by_name(pair: &mut Pair) -> String {
    let take: fn(Pin<&mut Pair>) -> Parts<'_> = Pair::parts;
    shown(take(Pin::new(pair)))
}

pub fn run() -> String {
    let mut pair = Pair { left: 3, right: "x".to_string() };
    let first = whole(&mut pair);
    let second = by_name(&mut pair);
    format!("{first} {second}")
}
