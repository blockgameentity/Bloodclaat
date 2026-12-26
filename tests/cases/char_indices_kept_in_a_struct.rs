// An iterator of a string put into a struct is a value of its own, as clap_lex keeps its short flags.
struct Flags<'a> {
    prefix: std::str::CharIndices<'a>,
    rest: Option<&'a str>,
}

fn split(s: &str) -> (&str, Option<&str>) {
    match s.find('!') {
        Some(at) => (&s[..at], Some(&s[at..])),
        None => (s, None),
    }
}

impl<'a> Flags<'a> {
    fn new(inner: &'a str) -> Self {
        let (prefix, rest) = split(inner);
        let prefix = prefix.char_indices();
        Self { prefix, rest }
    }

    fn next_flag(&mut self) -> Option<char> {
        if let Some((_, flag)) = self.prefix.next() {
            return Some(flag);
        }
        None
    }

    fn is_empty(&self) -> bool {
        self.rest.is_none() && self.prefix.as_str().is_empty()
    }
}

pub fn run() -> String {
    let text = String::from("vnq!x");
    let mut flags = Flags::new(&text);
    let mut out = String::new();
    while let Some(c) = flags.next_flag() {
        out.push(c);
        out.push(if flags.is_empty() { '1' } else { '0' });
    }
    out
}
