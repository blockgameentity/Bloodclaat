struct Name(String);

impl From<&str> for Name {
    fn from(s: &str) -> Self {
        assert!(!s.is_empty());
        Name(s.to_owned())
    }
}

struct Id(usize);

impl From<&str> for Id {
    fn from(s: &str) -> Self {
        Id(s.len())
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

impl<I: Into<Id>> IntoValue<Id> for I {
    fn into_value(self) -> Answer<Id> {
        Answer::Value(self.into())
    }
}

impl IntoValue<Name> for Option<&str> {
    fn into_value(self) -> Answer<Name> {
        match self {
            Some(s) => Answer::Value(s.into()),
            None => Answer::Reset,
        }
    }
}

impl IntoValue<Id> for Option<&str> {
    fn into_value(self) -> Answer<Id> {
        match self {
            Some(s) => Answer::Value(s.into()),
            None => Answer::Reset,
        }
    }
}

struct Arg {
    name: String,
    id: usize,
}

impl Arg {
    fn name(mut self, n: impl IntoValue<Name>) -> Self {
        self.name = match n.into_value() {
            Answer::Value(n) => n.0,
            Answer::Reset => "reset".to_owned(),
        };
        self
    }

    fn id(mut self, n: impl IntoValue<Id>) -> Self {
        match n.into_value() {
            Answer::Value(i) => self.id = i.0,
            Answer::Reset => self.id = 99,
        }
        self
    }
}

fn main() {
    let a = Arg { name: String::new(), id: 0 }.name("file").id("four");
    let b = Arg { name: String::new(), id: 0 }.name(None::<&str>).id(Some("ab"));
    let c = Arg { name: String::new(), id: 0 }.name(Answer::Value(Name::from("given"))).id(Some("abc"));
    let d = Arg { name: String::new(), id: 0 }.name(Name::from("own")).id("x");
    println!("{} {} {} {} {} {} {} {}", a.name, a.id, b.name, b.id, c.name, c.id, d.name, d.id);
}
