pub struct Name(pub String);

impl From<&str> for Name {
    fn from(s: &str) -> Self {
        assert!(!s.is_empty());
        Name(s.to_owned())
    }
}

pub struct Id(pub usize);

impl From<&str> for Id {
    fn from(s: &str) -> Self {
        Id(s.len())
    }
}

pub enum Answer<T> {
    Value(T),
    Reset,
}

pub trait IntoValue<T> {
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

pub struct Arg {
    pub name: String,
    pub id: usize,
}

impl Arg {
    pub fn new() -> Self {
        Arg { name: String::new(), id: 0 }
    }


    pub fn name(mut self, n: impl IntoValue<Name>) -> Self {
        self.name = match n.into_value() {
            Answer::Value(n) => n.0,
            Answer::Reset => "reset".to_owned(),
        };
        self
    }

    pub fn id(mut self, n: impl IntoValue<Id>) -> Self {
        match n.into_value() {
            Answer::Value(i) => self.id = i.0,
            Answer::Reset => self.id = 99,
        }
        self
    }
}

