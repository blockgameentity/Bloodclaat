// The bytes of a text that another method of the type lends, named first, as lettre's `HeaderName::as_ref` does.
use std::borrow::Cow;

struct Name(Cow<'static, str>);
impl AsRef<[u8]> for Name {
    fn as_ref(&self) -> &[u8] {
        let s: &str = self.as_ref();
        s.as_bytes()
    }
}
impl AsRef<str> for Name { fn as_ref(&self) -> &str { &self.0 } }

fn sum(name: &Name) -> u32 { let bytes: &[u8] = name.as_ref(); bytes.iter().map(|b| *b as u32).sum() }
fn starts<T: AsRef<[u8]>>(name: &T, with: &[u8]) -> bool { name.as_ref().starts_with(with) }

fn main() {
    let names = [Name(Cow::Borrowed("Subject")), Name(Cow::Owned(format!("X-{}", 7)))];
    for name in &names {
        let text: &str = name.as_ref();
        println!("{text} {} {}", sum(name), starts(name, b"X-"));
    }
}
