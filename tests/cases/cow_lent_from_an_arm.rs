// `&str` of a `Cow` in what an arm of an enum over a lifetime holds, as the values of an AWS signature.
use std::borrow::Cow;

struct Headers<'a> {
    content_sha256: Cow<'a, str>,
    token: Option<&'a str>,
}

struct Params<'a> {
    content_sha256: Cow<'a, str>,
    expires: String,
}

enum Values<'a> {
    Headers(Headers<'a>),
    Params(Params<'a>),
}

impl<'a> Values<'a> {
    fn content_sha256(&self) -> &str {
        match self {
            Values::Headers(values) => &values.content_sha256,
            Values::Params(values) => &values.content_sha256,
        }
    }
    fn rest(&self) -> &str {
        match self {
            Values::Headers(values) => values.token.unwrap_or("-"),
            Values::Params(values) => &values.expires,
        }
    }
}

fn read_value(input: &[u8]) -> Result<(Cow<'_, str>, &[u8]), String> {
    let next = input.iter().position(|&b| b == b',').unwrap_or(input.len());
    let (first, next) = input.split_at(next);
    let first = std::str::from_utf8(first).map_err(|_| "not utf-8".to_string())?;
    Ok((Cow::Borrowed(first), then_comma(next).unwrap()))
}

fn then_comma(s: &[u8]) -> Result<&[u8], String> {
    if s.is_empty() {
        Ok(s)
    } else if s.starts_with(b",") {
        Ok(&s[1..])
    } else {
        Err("expected delimiter `,`".to_string())
    }
}

fn main() {
    let text = String::from("lent");
    let all = [
        Values::Headers(Headers { content_sha256: Cow::Borrowed(&text), token: Some("t") }),
        Values::Params(Params { content_sha256: Cow::Owned("own".repeat(2)), expires: "9".into() }),
    ];
    for v in &all {
        println!("{} {}", v.content_sha256(), v.rest());
    }
    let mut rest: &[u8] = b"a,bc,,d";
    while !rest.is_empty() {
        let (value, next) = read_value(rest).unwrap();
        println!("{value:?} {}", next.len());
        rest = next;
    }
    println!("{:?}", read_value(b"\xff,"));
}
