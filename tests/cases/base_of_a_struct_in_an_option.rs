//! `..*base` where `base` is what an `Option<&T>` parameter carries, as in url's `parse_file`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Host {
    None,
    Named(u8),
}

struct Url {
    text: String,
    host: Host,
    query: Option<u32>,
    fragment: Option<u32>,
}

struct Parser {
    text: String,
}

impl Parser {
    fn parse(mut self, first: Option<char>, base: Option<&Url>) -> Result<Url, String> {
        if let Some(base) = base {
            match first {
                None => {
                    let before = match base.fragment {
                        Some(i) => &base.text[..i as usize],
                        None => &*base.text,
                    };
                    self.text.push_str(before);
                    Ok(Url { text: self.text, fragment: None, ..*base })
                }
                Some('?') => {
                    self.text.push('?');
                    Ok(Url { text: self.text, query: Some(0), fragment: None, ..*base })
                }
                Some(c) => Err(c.to_string()),
            }
        } else {
            Ok(Url { text: self.text, host: Host::None, query: None, fragment: None })
        }
    }
}

fn show(u: Result<Url, String>) {
    match u {
        Ok(u) => println!("{} {:?} {:?} {:?}", u.text, u.host, u.query, u.fragment),
        Err(e) => println!("no {e}"),
    }
}

fn main() {
    let base = Url { text: "a?b#c".to_string(), host: Host::Named(4), query: Some(1), fragment: Some(3) };
    show(Parser { text: String::new() }.parse(None, Some(&base)));
    show(Parser { text: "x".to_string() }.parse(Some('?'), Some(&base)));
    show(Parser { text: "x".to_string() }.parse(Some('#'), Some(&base)));
    show(Parser { text: "y".to_string() }.parse(None, None));
    println!("{}", base.text);
}
