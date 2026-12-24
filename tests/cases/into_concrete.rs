use std::ffi::{OsStr, OsString};

#[derive(Debug, Clone, PartialEq)]
struct Id(String);

impl From<&'static str> for Id {
    fn from(s: &'static str) -> Id {
        Id(s.to_owned())
    }
}

impl From<String> for Id {
    fn from(s: String) -> Id {
        Id(s)
    }
}

#[derive(Debug)]
struct Arg {
    id: Id,
    values: Vec<Id>,
}

impl Arg {
    fn new(id: impl Into<Id>) -> Arg {
        Arg { id: id.into(), values: Vec::new() }
    }

    fn value<T: Into<Id>>(mut self, v: T) -> Arg {
        self.values.push(v.into());
        self
    }

    fn values(mut self, all: impl IntoIterator<Item = impl Into<Id>>) -> Arg {
        self.values.extend(all.into_iter().map(Into::into));
        self
    }

    fn named<N: Into<Id>>(mut self, all: impl IntoIterator<Item = N>) -> Arg {
        self.values.extend(all.into_iter().map(|n| n.into()));
        self
    }

    fn conflicts(mut self, v: impl Into<Id>) -> Arg {
        let id = v.into();
        if id != self.id {
            self.values.push(id);
        }
        self
    }
}

struct Command {
    args: Vec<Arg>,
}

impl From<&'static str> for Arg {
    fn from(s: &'static str) -> Arg {
        Arg::new(s)
    }
}

impl Command {
    fn arg(mut self, a: impl Into<Arg>) -> Command {
        let a = a.into();
        self.args.push(a);
        self
    }
}

fn name(s: impl Into<OsString>) -> usize {
    let s: OsString = s.into();
    s.len()
}

fn stem<S: Into<OsString>>(s: S) -> String {
    let owned = s.into();
    let view: &OsStr = &owned;
    view.to_string_lossy().into_owned()
}

fn main() {
    let a = Arg::new("first").value("x").value(String::from("y")).value(Id::from("z"));
    let b = Arg::new(String::from("second")).conflicts("second").conflicts(String::from("other"));
    let c = Arg::new(a.id.clone()).values(["p", "q"]).named(vec![String::from("r")]);
    println!("{a:?}\n{b:?}\n{c:?}");
    println!("{}", a.id == c.id);
    let cmd = Command { args: Vec::new() }.arg("plain").arg(Arg::new("built").value("v"));
    for x in &cmd.args {
        println!("{:?} {:?}", x.id, x.values);
    }
    println!("{} {}", name("abc"), name(String::from("de")));
    println!("{}", stem(OsString::from("file")));
}
