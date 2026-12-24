use std::borrow::Cow;
fn seen(v: &str) -> Cow<'_, [u8]> { Cow::Borrowed(v.as_bytes()) }
fn main() {
    let text = String::from("ab");
    let c = seen(&text);
    println!("{} {:?}", c.len(), c);
}
