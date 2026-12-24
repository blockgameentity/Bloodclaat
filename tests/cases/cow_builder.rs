// toml_parser's decoder builds a string into a `Cow`, lending the source where one piece is all.
use std::borrow::Cow;

trait StringBuilder<'s> {
    fn push_str(&mut self, append: &'s str) -> bool;
    fn push_char(&mut self, append: char) -> bool;
}

impl<'s> StringBuilder<'s> for &'s str {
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

impl<'s> StringBuilder<'s> for Cow<'s, str> {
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

fn built<'s>(pieces: &[&'s str], end: Option<char>) -> Cow<'s, str> {
    let mut out: Cow<'s, str> = Cow::Borrowed("");
    for &p in pieces {
        out.push_str(p);
    }
    if let Some(c) = end {
        out.push_char(c);
    }
    out
}

pub fn run() -> String {
    let mut all = String::new();
    for (pieces, end) in [(&["one"][..], None), (&["one", "two"][..], None), (&["one"][..], Some('!'))] {
        let got = built(pieces, end);
        let lent = matches!(got, Cow::Borrowed(_));
        all.push_str(&format!("{got} {lent};"));
    }
    all
}
