//! `==` between a type of the crate and other types, by the impls written for each pair.
pub struct Name(u32, String);

impl PartialEq<Name> for Name {
    fn eq(&self, other: &Name) -> bool {
        self.0 == other.0
    }
}

impl PartialEq<str> for Name {
    fn eq(&self, other: &str) -> bool {
        self.1 == other
    }
}

impl PartialEq<Name> for str {
    fn eq(&self, other: &Name) -> bool {
        other == self
    }
}

impl<'a> PartialEq<&'a str> for Name {
    fn eq(&self, other: &&'a str) -> bool {
        self == *other
    }
}

impl PartialEq<Name> for &str {
    fn eq(&self, other: &Name) -> bool {
        *self == other
    }
}

impl PartialEq<String> for Name {
    fn eq(&self, other: &String) -> bool {
        self.1 == *other
    }
}

impl PartialEq<Name> for String {
    fn eq(&self, other: &Name) -> bool {
        other == self
    }
}

pub fn run() -> String {
    let a = Name(1, "a".to_string());
    let b = Name(1, "b".to_string());
    let s: &str = "a";
    let owned = String::from("b");
    format!(
        "{} {} {} {} {} {} {} {}\n",
        a == b,
        a == *s,
        *s == b,
        a == s,
        s != a,
        b == owned,
        owned == a,
        a != b
    )
}
