struct Name(String);

impl From<&str> for Name {
    fn from(s: &str) -> Self {
        Name(format!("borrowed {s}"))
    }
}

impl From<String> for Name {
    fn from(s: String) -> Self {
        Name(format!("owned {s}"))
    }
}

impl From<&std::ffi::OsStr> for Name {
    fn from(s: &std::ffi::OsStr) -> Self {
        Name(format!("os {}", s.to_string_lossy()))
    }
}

enum Answer<T> {
    Value(T),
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

fn show(n: impl IntoValue<Name>) -> String {
    match n.into_value() {
        Answer::Value(n) => n.0,
    }
}

pub fn run() -> String {
    let direct: Name = "a".into();
    let owned: Name = String::from("b").into();
    format!("{} {} {} {} {}", direct.0, owned.0, show("c"), show(String::from("d")), show(std::ffi::OsStr::new("e")))
}
