struct Id(String);

impl From<&'static str> for Id {
    fn from(s: &'static str) -> Id {
        Id(s.to_owned())
    }
}

trait Resettable {
    fn resettable(self) -> Option<Id>;
}

impl Resettable for &'static str {
    fn resettable(self) -> Option<Id> {
        Some(self.into())
    }
}
impl Resettable for Id {
    fn resettable(self) -> Option<Id> {
        Some(self)
    }
}


struct Group {
    args: Vec<Id>,
}

impl Group {
    fn arg(mut self, id: impl Resettable) -> Group {
        if let Some(id) = id.resettable() {
            self.args.push(id);
        }
        self
    }

    fn args(mut self, ns: impl IntoIterator<Item = impl Into<Id>>) -> Group {
        for n in ns {
            let id: Id = n.into();
            self = self.arg(id);
        }
        self
    }
}

fn main() {
    let g = Group { args: Vec::new() }.arg("a").args(["b", "c"]);
    for id in &g.args {
        println!("{}", id.0);
    }
}
