#[derive(Debug)]
struct Cmd {
    name: String,
    hidden: bool,
    about: Option<String>,
    subs: Vec<Cmd>,
}

impl Cmd {
    fn new(name: impl Into<String>) -> Self {
        Cmd { name: name.into(), hidden: false, about: None, subs: Vec::new() }
    }

    fn hide(mut self, yes: bool) -> Self {
        self.hidden = yes;
        self
    }

    fn about(mut self, text: impl Into<String>) -> Self {
        self.about = Some(text.into());
        self
    }

    fn subcommand(mut self, sub: impl Into<Self>) -> Self {
        self.subs.push(sub.into());
        self
    }

    fn subcommands(mut self, subs: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        for s in subs {
            self = self.subcommand(s);
        }
        self
    }

    fn get_subcommands(&self) -> impl Iterator<Item = &Cmd> {
        self.subs.iter()
    }

    fn copy_tree(&self) -> Cmd {
        let mut cmd = Cmd::new(self.name.clone()).hide(self.hidden).subcommands(self.get_subcommands().map(Cmd::copy_tree));
        if self.about.is_some() {
            cmd = cmd.about(self.about.clone().unwrap());
        }
        cmd
    }
}

fn main() {
    let root = Cmd::new("root").subcommand(Cmd::new("a").about("first").subcommand(Cmd::new("b").hide(true))).subcommand(Cmd::new("c"));
    let help = Cmd::new("help").subcommands(root.get_subcommands().map(Cmd::copy_tree));
    println!("{help:?}");
}
