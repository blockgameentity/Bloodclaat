//! The bytes and the text a copied reader keeps, replaced for the length of a call and put back, as aws-smithy-xml's
//! `dispatch_subslice` and `dispatch_text`.
use std::borrow::Cow;

#[derive(Clone)]
pub struct Reader<'a> {
    input: &'a [u8],
    text: Option<Cow<'a, str>>,
    depth: u32,
    marks: &'static Marks,
}

pub struct Marks {
    open: u8,
    names: [u8; 2],
}

static MARKS: Marks = Marks { open: 60, names: [104, 111] };

impl<'a> Reader<'a> {
    fn within<R>(&mut self, sub: &'a [u8], f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = std::mem::replace(&mut self.input, sub);
        let text = self.text.take();
        self.depth += 1;
        let r = f(self);
        self.depth -= 1;
        self.input = saved;
        self.text = text;
        r
    }
    fn with_text<R>(&mut self, text: &'a str, f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = std::mem::replace(&mut self.input, b"");
        let before = self.text.replace(Cow::Borrowed(text));
        let r = f(self);
        self.input = saved;
        self.text = before;
        r
    }
    fn taken(&mut self) -> usize {
        let all = std::mem::take(&mut self.input);
        let left = self.input.len();
        self.input = &all[1..];
        all.len() * 10 + left
    }
    fn next(&mut self) -> Option<u8> {
        let (first, rest) = self.input.split_first()?;
        self.input = rest;
        Some(*first)
    }
    fn shown(&self) -> String {
        let known = self.input.iter().filter(|b| self.marks.names.contains(b)).count();
        format!("{}:{}:{}:{known}{}", String::from_utf8_lossy(self.input), self.text.as_deref().unwrap_or("-"), self.depth, self.marks.open)
    }
}

pub fn run() -> String {
    let data = b"hello world".to_vec();
    let mut r = Reader { input: &data, text: Some("t".into()), depth: 0, marks: &MARKS };
    let mut before = r.clone();
    let a = r.within(&data[1..3], |r| r.shown());
    let b = r.with_text("made", |r| r.shown());
    let c = r.within(&data[6..], |r| {
        let first = r.next();
        let inner = r.within(&data[2..4], |r| (r.next(), r.shown()));
        (first, inner, r.with_text("in", |r| r.shown()), r.shown())
    });
    let d = (r.taken(), r.next(), r.shown());
    before.next();
    format!("{a} {b} {c:?} {d:?} {}", before.shown())
}
