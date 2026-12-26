// `Cow::to_mut()` handed to a function or a trait's method that writes through it: what is
// written is in the `Cow` after the call.
use std::borrow::Cow;

trait Accumulate {
    fn accumulate(&mut self, more: &str);
}

impl Accumulate for String {
    fn accumulate(&mut self, more: &str) {
        self.push_str(more);
    }
}

fn add(text: &mut String) {
    text.push('!');
}

impl<'a> Accumulate for Cow<'a, str> {
    fn accumulate(&mut self, more: &str) {
        self.to_mut().accumulate(more);
        add(self.to_mut());
    }
}

fn main() {
    let mut text: Cow<str> = Cow::Borrowed("a");
    text.accumulate("bc");
    add(text.to_mut());
    println!("{text} {}", matches!(text, Cow::Owned(_)));
}
