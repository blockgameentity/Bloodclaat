//! A target parsed: its parts, and what is refused.

use http::uri::InvalidUri;
use http::{Request, Uri};

/// What a client asks of an endpoint's address.
fn parts(text: &str) -> Result<(String, String, String), String> {
    let parsed: Uri = text.parse().map_err(|e| format!("invalid endpoint URI: {e}"))?;
    let scheme = parsed.scheme_str().unwrap_or_default();
    let authority = parsed.authority().map(|a| a.as_str()).unwrap_or_default();
    let path = parsed.path_and_query().map(|pq| pq.as_str()).unwrap_or_default();
    Ok((scheme.to_string(), authority.to_string(), path.to_string()))
}

fn whole(text: &str) -> Result<Uri, InvalidUri> {
    text.parse::<Uri>()
}

pub fn run() {
    let long = format!("/{}", "a".repeat(65534));
    let scheme = format!("{}://h", "s".repeat(65));
    let texts = [
        "http://h:8/p?q=2#f", "HTTPS://User:p%20w@Ex.org", "http://h?q", "http://h#f", "foo+Bar://h/x", "h:80", "h", "/", "*", "/a?b?c",
        "/a{b}\"|", "http://[::1]:90/", "/é", "", "?", "a b", "/a b", "/a`", "/a?\"", "http://", "http:///p", "h/p", "h:1:2", "[::1",
        "http://a@/", "http://a%20b/", "http://h:x/", "http://[a]b]/", "a:b:c:d:e:f:g:h:i:j", "://h", "?q",
        long.as_str(), scheme.as_str(),
    ];
    for text in texts {
        println!("{:?}", parts(text));
        match whole(text) {
            Ok(u) => println!("{u} {u:?} {:?} {:?} {:?} {:?}", u.path(), u.query(), u.host(), u.port_u16()),
            Err(e) => println!("{e} {e:?}"),
        }
    }
    let one = whole("http://H.org/A").unwrap();
    println!("{} {}", one == whole("HTTP://h.ORG/A").unwrap(), one == whole("http://h.org/a").unwrap());
    if let (Some(a), Some(p)) = (one.authority(), one.path_and_query()) {
        println!("{a} {a:?} {} {:?} {p} {p:?} {} {:?}", a.host(), a.port_u16(), p.path(), p.query());
    }
    println!("{:?}", Request::builder().uri("h:1:2").body(()).map(|r| r.uri().to_string()));
}
