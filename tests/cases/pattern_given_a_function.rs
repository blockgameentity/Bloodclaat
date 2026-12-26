//! A trait for `char`, `&str` and everything that can be called on a `char`, given a function by its name,
//! as url's `Pattern`.
#[derive(Clone)]
pub struct Input<'i> {
    chars: std::str::Chars<'i>,
}

pub trait Pattern {
    fn split_prefix(self, input: &mut Input) -> bool;
}

impl Pattern for char {
    fn split_prefix(self, input: &mut Input) -> bool {
        input.next() == Some(self)
    }
}

impl Pattern for &str {
    fn split_prefix(self, input: &mut Input) -> bool {
        for c in self.chars() {
            if input.next() != Some(c) {
                return false;
            }
        }
        true
    }
}

impl<F: FnMut(char) -> bool> Pattern for F {
    fn split_prefix(self, input: &mut Input) -> bool {
        input.next().map_or(false, self)
    }
}

impl<'i> Input<'i> {
    fn new(text: &'i str) -> Self {
        Input { chars: text.chars() }
    }
    fn starts_with<P: Pattern>(&self, p: P) -> bool {
        p.split_prefix(&mut self.clone())
    }
    fn split_prefix<P: Pattern>(&self, p: P) -> Option<Self> {
        let mut remaining = self.clone();
        if p.split_prefix(&mut remaining) {
            Some(remaining)
        } else {
            None
        }
    }
}

impl Iterator for Input<'_> {
    type Item = char;
    fn next(&mut self) -> Option<char> {
        self.chars.by_ref().find(|&c| !matches!(c, '\t' | '\n' | '\r'))
    }
}

fn ascii_alpha(ch: char) -> bool {
    ch.is_ascii_alphabetic()
}

fn main() {
    let input = Input::new("h\tttp://a");
    println!("{} {}", input.starts_with(ascii_alpha), Input::new("1").starts_with(ascii_alpha));
    println!("{} {}", input.starts_with('h'), input.starts_with("http"));
    println!("{:?}", input.split_prefix("http:").map(|rest| rest.collect::<String>()));
}
