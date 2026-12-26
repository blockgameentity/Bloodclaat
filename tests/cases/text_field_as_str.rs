// A function that answers a text field through `as_str`, at its end, from a branch and by `return`.
struct Held {
    text: String,
    other: Option<String>,
}

impl Held {
    fn as_str(&self) -> &str {
        self.text.as_str()
    }
    fn either(&self, first: bool) -> &str {
        if first { self.text.as_str() } else { self.other.as_deref().unwrap_or("none") }
    }
    fn early(&self, first: bool) -> &str {
        if first {
            return self.text.as_str();
        }
        "late"
    }
    fn matched(&self) -> &str {
        match &self.other {
            Some(s) => s.as_str(),
            None => self.text.as_str(),
        }
    }
    fn len(&self) -> usize {
        self.as_str().len()
    }
}

struct Wrapped(Held);

impl Wrapped {
    fn name(&self) -> &str {
        self.0.text.as_str()
    }
}

fn main() {
    let mut a = Held { text: "abc".to_string(), other: None };
    println!("{} {} {} {} {} {}", a.as_str(), a.either(true), a.either(false), a.early(true), a.early(false), a.len());
    println!("{}", a.matched());
    a.other = Some("other".to_string());
    a.text.push('d');
    println!("{} {} {}", a.matched(), a.either(false), a.as_str());
    println!("{}", Wrapped(a).name());
}
