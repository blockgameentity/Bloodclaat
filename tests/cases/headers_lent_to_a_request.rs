//! Structs of references compared and shown inside a list that another struct is lent to fill, as httparse's
//! `Request` with its `Header`s.
use std::fmt;

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Header<'a> {
    pub name: &'a str,
    pub value: &'a [u8],
}

impl fmt::Debug for Header<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut f = f.debug_struct("Header");
        f.field("name", &self.name);
        if let Ok(value) = std::str::from_utf8(self.value) {
            f.field("value", &value);
        } else {
            f.field("value", &self.value);
        }
        f.finish()
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Request<'h, 'b: 'h> {
    pub method: Option<&'b str>,
    pub headers: &'h mut [Header<'b>],
}

fn main() {
    let text = b"host: a".to_vec();
    let mut one = [Header { name: "host", value: &text[6..] }, Header { name: "x", value: &[255] }];
    let mut two = one;
    let first = Request { method: Some("GET"), headers: &mut one };
    println!("{first:?}");
    let second = Request { method: Some("GET"), headers: &mut two };
    println!("{}", first == second);
    println!("{}", first.headers[0] == second.headers[1]);
}
