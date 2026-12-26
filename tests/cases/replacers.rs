//! What replaces a match, for a `&String`, a `&Vec<u8>` and a `Cow`, as regex's `Replacer`.
use std::borrow::Cow;

struct Caps { word: String }

impl Caps {
    fn expand(&self, with: &str, dst: &mut String) { dst.push_str(&with.replace("$0", &self.word)); }
    fn expand_bytes(&self, with: &[u8], dst: &mut Vec<u8>) {
        for b in with { if *b == b'$' { dst.extend_from_slice(self.word.as_bytes()); } else { dst.push(*b); } }
    }
}

trait Replacer {
    fn replace_append(&mut self, caps: &Caps, dst: &mut String);
    fn no_expansion(&mut self) -> Option<Cow<'_, str>> { None }
}

impl<'a> Replacer for &'a str {
    fn replace_append(&mut self, caps: &Caps, dst: &mut String) { caps.expand(*self, dst); }
    fn no_expansion(&mut self) -> Option<Cow<'_, str>> { no_expansion(self) }
}

impl<'a> Replacer for &'a String {
    fn replace_append(&mut self, caps: &Caps, dst: &mut String) { self.as_str().replace_append(caps, dst) }
    fn no_expansion(&mut self) -> Option<Cow<'_, str>> { no_expansion(self) }
}

impl<'a> Replacer for &'a Cow<'a, str> {
    fn replace_append(&mut self, caps: &Caps, dst: &mut String) { self.as_ref().replace_append(caps, dst) }
    fn no_expansion(&mut self) -> Option<Cow<'_, str>> { no_expansion(self) }
}

trait BytesReplacer { fn replace_append(&mut self, caps: &Caps, dst: &mut Vec<u8>); }

impl<'a> BytesReplacer for &'a [u8] {
    fn replace_append(&mut self, caps: &Caps, dst: &mut Vec<u8>) { caps.expand_bytes(*self, dst); }
}

impl<'a> BytesReplacer for &'a Vec<u8> {
    fn replace_append(&mut self, caps: &Caps, dst: &mut Vec<u8>) { caps.expand_bytes(*self, dst); }
}

fn no_expansion<T: AsRef<str>>(replacement: &T) -> Option<Cow<'_, str>> {
    let replacement = replacement.as_ref();
    match replacement.as_bytes().iter().position(|b| *b == b'$') {
        Some(_) => None,
        None => Some(Cow::Borrowed(replacement)),
    }
}

fn main() {
    let own = String::from("<$0>");
    let bare = String::from("x");
    let cow: Cow<str> = Cow::Owned(format!("[{}]", "$0"));
    let caps = Caps { word: "w".to_string() };
    let mut out = String::new();
    <&str as Replacer>::replace_append(&mut "($0)", &caps, &mut out);
    <&String as Replacer>::replace_append(&mut &own, &caps, &mut out);
    <&Cow<str> as Replacer>::replace_append(&mut &cow, &caps, &mut out);
    println!("{out} {:?} {:?}", <&String as Replacer>::no_expansion(&mut &bare), <&Cow<str> as Replacer>::no_expansion(&mut &cow));
    println!("{own} {bare} {cow}");
    let bytes = vec![b'a', b'$'];
    let mut all = vec![];
    <&[u8] as BytesReplacer>::replace_append(&mut &bytes[..], &caps, &mut all);
    <&Vec<u8> as BytesReplacer>::replace_append(&mut &bytes, &caps, &mut all);
    println!("{all:?}");
    println!("{bytes:?}");
}
