// A trait of the program for text answers a part of it in an Option, and the part goes on in what a method answers.
trait TextExt {
    fn cut(&self, prefix: &str) -> Option<&Self>;
    fn halves(&self, mark: &str) -> Option<(&Self, &Self)>;
}

impl TextExt for str {
    fn cut(&self, prefix: &str) -> Option<&Self> {
        self.strip_prefix(prefix)
    }

    fn halves(&self, mark: &str) -> Option<(&Self, &Self)> {
        self.split_once(mark)
    }
}

struct Arg<'s> {
    inner: &'s str,
}

struct Shorts<'s> {
    all: &'s str,
    at: usize,
}

impl<'s> Shorts<'s> {
    fn new(all: &'s str) -> Self {
        Shorts { all, at: 0 }
    }

    fn next(&mut self) -> Option<char> {
        let c = self.all[self.at..].chars().next()?;
        self.at += c.len_utf8();
        Some(c)
    }
}

impl<'s> Arg<'s> {
    fn to_long(&self) -> Option<(&'s str, Option<&'s str>)> {
        let raw = self.inner;
        let rest = raw.cut("--")?;
        if rest.is_empty() {
            return None;
        }
        let (flag, value) = if let Some((flag, value)) = rest.halves("=") {
            (flag, Some(value))
        } else {
            (rest, None)
        };
        Some((flag, value))
    }

    fn to_short(&self) -> Option<Shorts<'s>> {
        if let Some(rest) = self.inner.cut("-") {
            if rest.cut("-").is_some() || rest.is_empty() { None } else { Some(Shorts::new(rest)) }
        } else {
            None
        }
    }
}

fn main() {
    for text in ["--name=va=lue", "--all", "--", "-xvé", "-", "plain"] {
        let arg = Arg { inner: text };
        println!("{text}: {:?}", arg.to_long());
        if let Some(mut shorts) = arg.to_short() {
            while let Some(c) = shorts.next() {
                println!("  {c}");
            }
        }
    }
}
