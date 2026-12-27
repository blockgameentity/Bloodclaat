//! One program with two versions of `http`, one of them under another name. They answer alike but for a few things.
use std::convert::TryFrom;

#[derive(Debug, Clone)]
enum Parsed {
    Old(older::Uri),
    New(http::Uri),
}

#[derive(Debug, Clone)]
struct Target {
    text: String,
    parsed: Parsed,
}

impl Target {
    fn path(&self) -> &str {
        match &self.parsed {
            Parsed::Old(u) => u.path(),
            Parsed::New(u) => u.path(),
        }
    }

    fn query(&self) -> Option<&str> {
        match &self.parsed {
            Parsed::Old(u) => u.query(),
            Parsed::New(u) => u.query(),
        }
    }
}

impl From<older::Uri> for Target {
    fn from(uri: older::Uri) -> Self {
        Target { text: uri.to_string(), parsed: Parsed::Old(uri) }
    }
}

impl From<http::Uri> for Target {
    fn from(uri: http::Uri) -> Self {
        Target { text: uri.to_string(), parsed: Parsed::New(uri) }
    }
}

impl TryFrom<String> for Target {
    type Error = older::uri::InvalidUri;
    fn try_from(text: String) -> Result<Self, Self::Error> {
        let parsed = Parsed::Old(text.parse()?);
        Ok(Target { text, parsed })
    }
}

fn targets() {
    for text in ["/a/b?c=d", "http://example.com", "HTTP://example.com/x", "/caf\u{e9}", "/a?\u{e9}", "/a#\u{e9}", "", "a b"] {
        let old = text.parse::<older::Uri>();
        let new = text.parse::<http::Uri>();
        println!("{text:?} {old:?} {new:?}");
        if let Ok(uri) = old {
            let made = Target::from(uri);
            println!("  {} {} {:?} {:?}", made.text, made.path(), made.query(), made.parsed);
        }
        if let Ok(uri) = new {
            let made: Target = uri.into();
            println!("  {} {} {:?} {:?}", made.text, made.path(), made.query(), made.parsed);
        }
    }
    println!("{:?}", Target::try_from(String::from("/ok")).map(|t| t.text));
    println!("{:?}", Target::try_from(String::from("/\u{e9}")).map(|t| t.text));
}

fn methods() {
    for text in ["GET", "PROPFIND", "A#B", "it's", "a b", ""] {
        let old = older::Method::from_bytes(text.as_bytes());
        let new = http::Method::from_bytes(text.as_bytes());
        println!("{text:?} {old:?} {new:?}");
    }
    println!("{} {}", older::Method::PUT, http::Method::PUT.as_str());
    for name in ["GET", "POST", "PUT", "DELETE", "HEAD", "OPTIONS", "CONNECT", "PATCH", "TRACE", "QUERY", "OTHER"] {
        let old = older::Method::from_bytes(name.as_bytes()).unwrap();
        let new = http::Method::from_bytes(name.as_bytes()).unwrap();
        println!("{name} {} {} {} {}", old.is_safe(), old.is_idempotent(), new.is_safe(), new.is_idempotent());
    }
    println!("{} {}", http::Method::QUERY, http::Method::QUERY.is_safe());
}

fn headers() {
    for text in ["X-Made", "a\"b", "a b", "\u{e9}"] {
        let old = older::header::HeaderName::from_bytes(text.as_bytes());
        let new = http::header::HeaderName::from_bytes(text.as_bytes());
        println!("{text:?} {old:?} {new:?}");
        let old = older::HeaderValue::from_str(text);
        let new = http::HeaderValue::from_str(text);
        println!("  {old:?} {new:?}");
    }
    for text in ["plain", "\u{e9}"] {
        println!("{:?} {:?}", older::HeaderValue::try_from(String::from(text)), http::HeaderValue::try_from(text.to_string()));
        println!("{:?} {:?}", older::Uri::try_from(format!("/{text}")), http::Uri::try_from(format!("/{text}").as_str()));
    }
    println!("{} {}", older::HeaderValue::from_str("a\nb").is_err(), http::HeaderValue::from_str("a\nb").is_err());
    let mut map = older::HeaderMap::new();
    map.insert("b", older::HeaderValue::from_static("1"));
    map.append("a", older::HeaderValue::from_static("2"));
    map.append("b", older::HeaderValue::from_static("3"));
    for (name, value) in &map {
        println!("{name} {value:?}");
    }
    println!("{:?} {}", map.get("B"), map.len());
}

fn statuses() {
    for code in [99u16, 103, 200, 404, 425, 599] {
        let old = older::StatusCode::from_u16(code);
        let new = http::StatusCode::from_u16(code);
        println!("{code} {old:?} {}", old.is_ok() == new.is_ok());
        if let Ok(status) = new {
            println!("  {status} {:?}", status.canonical_reason());
        }
        if let Ok(status) = old {
            println!("  {status} {:?} {}", status.canonical_reason(), status.is_client_error());
        }
    }
    println!("{}", older::StatusCode::NOT_FOUND == older::StatusCode::from_u16(404).unwrap());
}

fn main() {
    targets();
    methods();
    headers();
    statuses();
}
