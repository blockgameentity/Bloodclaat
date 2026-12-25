//! Bytes of a `&str` answered inside another type, and the `&str` itself answered as what it reads
//! alike, as serde_core's visitors do.

use std::path::Path;

fn bytes<'a>(s: &'a str) -> Result<&'a [u8], ()> {
    Ok(s.as_bytes())
}

fn path<'a>(s: &'a str) -> Result<&'a Path, ()> {
    Ok(s.as_ref())
}

pub fn run() -> String {
    let text = String::from("ab");
    format!("{:?} {:?}", bytes(&text), path(&text))
}
