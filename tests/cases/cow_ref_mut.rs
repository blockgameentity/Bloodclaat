// `ref mut` into a `Cow<str>` and `to_mut`, as toml_parser's `StringBuilder`: the arm for a borrowed
// text calls the impl for `&str`, which may answer false, and only then is the text copied.
use std::borrow::Cow;

trait Builder<'s> {
    fn clear(&mut self);
    fn push_str(&mut self, append: &'s str) -> bool;
    fn push_char(&mut self, append: char) -> bool;
}

impl<'s> Builder<'s> for &'s str {
    fn clear(&mut self) {
        *self = &self[0..0];
    }
    fn push_str(&mut self, append: &'s str) -> bool {
        if self.is_empty() {
            *self = append;
            true
        } else {
            false
        }
    }
    fn push_char(&mut self, _append: char) -> bool {
        false
    }
}

impl<'s> Builder<'s> for Cow<'s, str> {
    fn clear(&mut self) {
        match self {
            Cow::Borrowed(s) => {
                s.clear();
            }
            Cow::Owned(s) => s.clear(),
        }
    }
    fn push_str(&mut self, append: &'s str) -> bool {
        match self {
            Cow::Borrowed(s) => {
                if !s.push_str(append) {
                    self.to_mut().push_str(append);
                }
            }
            Cow::Owned(s) => s.push_str(append),
        }
        true
    }
    fn push_char(&mut self, append: char) -> bool {
        self.to_mut().push(append);
        true
    }
}

fn say(text: &Cow<str>) {
    let kind = match text {
        Cow::Borrowed(_) => "borrowed",
        Cow::Owned(_) => "owned",
    };
    println!("{kind} {text:?}");
}

fn build<'s>(out: &mut dyn Builder<'s>, parts: &[&'s str]) {
    out.clear();
    for part in parts {
        assert!(out.push_str(part));
    }
}

fn main() {
    let mut text: Cow<str> = Cow::Borrowed("old");
    build(&mut text, &["one"]);
    say(&text);
    build(&mut text, &["two", "three"]);
    say(&text);
    build(&mut text, &["four"]);
    say(&text);
    let mut other: Cow<str> = Cow::Borrowed("");
    assert!(other.push_char('x'));
    say(&other);
    let mut owned = String::from("s");
    build(&mut owned, &["five", "six"]);
    println!("{owned}");
    let mut slice: &str = "old";
    build(&mut slice, &["kept"]);
    println!("{slice}");
    assert!(!slice.push_str("more"));
    slice.clear();
    println!("[{slice}]");
}
impl<'s> Builder<'s> for String {
    fn clear(&mut self) {
        self.clear();
    }
    fn push_str(&mut self, append: &'s str) -> bool {
        self.push_str(append);
        true
    }
    fn push_char(&mut self, append: char) -> bool {
        self.push(append);
        true
    }
}
