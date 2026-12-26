//! A trait's generic method on `String`, `&str` and `&Path`, as serde's `Deserialize`: Blood has
//! the last two as one type, so one of the impls is plain functions, copied for each source given.
use std::path::{Path, PathBuf};

pub trait Source<'a>: Sized {
    type Error;
    fn text(self) -> Result<&'a str, Self::Error>;
}

pub trait Read<'a>: Sized {
    fn read<S: Source<'a>>(from: S) -> Result<Self, S::Error>;
}

impl<'a> Read<'a> for String {
    fn read<S: Source<'a>>(from: S) -> Result<Self, S::Error> {
        Ok(format!("owned {}", from.text()?))
    }
}

impl<'a> Read<'a> for &'a str {
    fn read<S: Source<'a>>(from: S) -> Result<Self, S::Error> {
        from.text()
    }
}

impl<'a> Read<'a> for &'a Path {
    fn read<S: Source<'a>>(from: S) -> Result<Self, S::Error> {
        from.text().map(Path::new)
    }
}

struct Words<'a> {
    rest: std::str::Split<'a, char>,
}

impl<'a> Source<'a> for Words<'a> {
    type Error = String;
    fn text(mut self) -> Result<&'a str, String> {
        self.rest.next().ok_or_else(|| "no more words".to_string())
    }
}

struct Lines<'a> {
    rest: std::str::Split<'a, char>,
    at: usize,
}

impl<'a> Source<'a> for Lines<'a> {
    type Error = usize;
    fn text(mut self) -> Result<&'a str, usize> {
        self.rest.nth(self.at).ok_or(self.at)
    }
}

fn lines(of: &str, at: usize) -> Lines<'_> {
    Lines { rest: of.split('\n'), at }
}

fn words(of: &str) -> Words<'_> {
    Words { rest: of.split(' ') }
}

struct Tag<'a> {
    name: &'a str,
    size: usize,
}

impl<'a> Read<'a> for Tag<'a> {
    fn read<S: Source<'a>>(from: S) -> Result<Self, S::Error> {
        let name = <&'a str>::read(from)?;
        Ok(Tag { name, size: name.len() })
    }
}

fn through<'a, T: Read<'a>, S: Source<'a>>(from: S) -> Result<T, S::Error> {
    T::read(from)
}

pub trait Sink {
    fn put(&mut self, text: &str);
}

impl Sink for String {
    fn put(&mut self, text: &str) {
        self.push_str(text);
    }
}

struct Count(usize);

impl Sink for Count {
    fn put(&mut self, text: &str) {
        self.0 += text.len();
    }
}

pub trait Write {
    fn write<S: Sink>(&self, to: &mut S);
}

impl Write for str {
    fn write<S: Sink>(&self, to: &mut S) {
        to.put(self);
    }
}

impl Write for String {
    fn write<S: Sink>(&self, to: &mut S) {
        to.put("String:");
        to.put(self);
    }
}

impl Write for Path {
    fn write<S: Sink>(&self, to: &mut S) {
        to.put("Path:");
        to.put(&self.display().to_string());
    }
}

impl Write for PathBuf {
    fn write<S: Sink>(&self, to: &mut S) {
        to.put("PathBuf:");
        to.put(&self.display().to_string());
    }
}

fn both<T: Write + ?Sized>(what: &T) -> String {
    let mut text = String::new();
    what.write(&mut text);
    let mut count = Count(0);
    what.write(&mut count);
    format!("{text} {}\n", count.0)
}

pub fn run() -> String {
    let mut out = String::new();
    let text = "first line\nsecond line".to_string();
    let own: Result<String, String> = Read::read(words("a b c"));
    out += &format!("{own:?}\n");
    let lent: Result<&str, String> = Read::read(words("d e f"));
    out += &format!("{lent:?}\n");
    let path: Result<&Path, String> = Read::read(words("g h i"));
    out += &format!("{:?}\n", path.map(|p| p.display().to_string()));
    let short: Result<&Path, String> = Read::read(words("alone"));
    out += &format!("{:?}\n", short.map(|p| p.display().to_string()));
    let line: Result<&str, usize> = Read::read(lines(&text, 1));
    out += &format!("{line:?}\n");
    let past: Result<&str, usize> = Read::read(lines(&text, 2));
    out += &format!("{past:?}\n");
    let second: Result<&Path, usize> = Read::read(lines(&text, 0));
    out += &format!("{:?}\n", second.map(|p| p.display().to_string()));
    for from in ["tag one", ""] {
        if let Ok(tag) = Tag::read(words(from)) {
            out += &format!("{:?} {}\n", tag.name, tag.size);
        }
    }
    let given = through::<&str, _>(lines(&text, 0));
    out += &format!("{given:?}\n");
    let given = through::<&str, _>(words("j k"));
    out += &format!("{given:?}\n");
    let given = through::<&Path, _>(words("j k"));
    out += &format!("{:?}\n", given.map(|p| p.display().to_string()));
    let given = through::<String, _>(words("l m"));
    out += &format!("{given:?}\n");
    out += &both("a");
    out += &both(&"b".to_string());
    out += &both(Path::new("c"));
    out + &both(&PathBuf::from("d"))
}
