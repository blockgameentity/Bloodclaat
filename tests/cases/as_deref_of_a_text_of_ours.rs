use std::ops::Deref;

#[derive(Clone, Default)]
pub struct Str {
    name: String,
}

impl Str {
    fn as_str(&self) -> &str {
        &self.name
    }
}

impl Deref for Str {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

struct Arg {
    long: Option<Str>,
    heading: Option<Option<Str>>,
}

impl Arg {
    pub fn get_long(&self) -> Option<&str> {
        self.long.as_deref()
    }

    pub fn get_heading(&self) -> Option<&str> {
        self.heading.as_ref().map(|s| s.as_deref()).unwrap_or_default()
    }
}

fn main() {
    let a = Arg { long: Some(Str { name: "all".into() }), heading: Some(Some(Str { name: "Options".into() })) };
    println!("{:?} {:?}", a.get_long(), a.get_heading());
    let b = Arg { long: None, heading: None };
    println!("{:?} {:?}", b.get_long(), b.get_heading());
    if let Some(long) = a.long.as_deref() {
        println!("{long} {}", a.long.as_deref() == Some("all"));
    }
}
