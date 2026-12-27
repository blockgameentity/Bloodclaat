//! `Debug` of a struct with a `&mut [T]` in it, as httparse's `Request`.
use std::fmt;
use std::mem::MaybeUninit;

#[derive(Copy, Clone, PartialEq, Eq)]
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
pub struct Request<'headers, 'buf> {
    pub method: Option<&'buf str>,
    pub version: Option<u8>,
    pub headers: &'headers mut [Header<'buf>],
}

/// As `parse_with_uninit_headers`: a header in another type of a signature is kept by where its bytes lie.
fn filled(headers: &mut [MaybeUninit<Header<'_>>]) -> usize {
    headers.len()
}

fn main() {
    let text = vec![98u8];
    let odd = vec![255u8];
    let mut headers = [Header { name: "a", value: &text }, Header { name: "c", value: &odd }];
    let request = Request { method: Some("GET"), version: None, headers: &mut headers };
    println!("{request:?}");
    println!("{}", filled(&mut [MaybeUninit::uninit(), MaybeUninit::uninit()]));
}
