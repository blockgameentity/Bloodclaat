//@ gap: where its answer cannot stand for it
struct Name(String);

impl From<&str> for Name {
    fn from(s: &str) -> Self {
        assert!(!s.is_empty());
        Name(s.to_owned())
    }
}

enum Answer<T> {
    Value(T),
    Reset,
}

trait IntoValue<T> {
    fn into_value(self) -> Answer<T>;
}

impl<T> IntoValue<T> for Answer<T> {
    fn into_value(self) -> Answer<T> {
        self
    }
}

impl<I: Into<Name>> IntoValue<Name> for I {
    fn into_value(self) -> Answer<Name> {
        Answer::Value(self.into())
    }
}

// The line is printed before the conversion, which may panic: converting at the call would not print it.
fn name(n: impl IntoValue<Name>) -> usize {
    println!("naming");
    match n.into_value() {
        Answer::Value(n) => n.0.len(),
        Answer::Reset => 0,
    }
}

fn main() {
    println!("{}", name("file"));
}
