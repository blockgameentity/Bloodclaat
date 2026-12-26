// `self.get_about().unwrap().clone()` handed on inside an enum.
#[derive(Clone, Debug, PartialEq)]
struct Styled(String);

enum Resettable<T> {
    Value(T),
    Reset,
}

impl<T> Resettable<T> {
    fn into_option(self) -> Option<T> {
        match self {
            Self::Value(t) => Some(t),
            Self::Reset => None,
        }
    }
}

#[derive(Default)]
struct Command {
    name: String,
    about: Option<Styled>,
}

impl Command {
    fn about(mut self, about: Resettable<Styled>) -> Self {
        self.about = about.into_option();
        self
    }

    fn get_about(&self) -> Option<&Styled> {
        self.about.as_ref()
    }

    fn copied(&self) -> Command {
        let mut cmd = Command { name: self.name.clone(), about: None };
        if self.get_about().is_some() {
            cmd = cmd.about(Resettable::Value(self.get_about().unwrap().clone()));
        }
        cmd
    }

    fn owned(&self) -> Command {
        let mut cmd = Command { name: self.name.clone(), about: None };
        if self.get_about().is_some() {
            cmd = cmd.about(Resettable::Value(self.get_about().expect("asked above").clone()));
        }
        cmd
    }
}

pub fn run() -> String {
    let one = Command { name: "one".into(), ..Default::default() }.about(Resettable::Value(Styled("first".into())));
    let two = Command { name: "two".into(), ..Default::default() }.about(Resettable::Reset);
    let mut out = String::new();
    for cmd in [&one, &two] {
        let mut copy = cmd.copied();
        if let Some(about) = copy.about.as_mut() {
            about.0.push('!');
        }
        out.push_str(&format!("{} {:?} {:?} {:?}; ", copy.name, copy.about, cmd.owned().about, cmd.about));
    }
    out
}
