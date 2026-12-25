// Ids of arguments a `&self` parser lends, gathered into a list and then removed from a matcher,
// as clap's remove_overrides does, and required ids gathered while a matcher's entries are walked.
#[derive(Clone, PartialEq, Debug)]
struct Id(String);

struct Arg {
    id: Id,
    overrides: Vec<Id>,
    requires: Vec<Id>,
}

impl Arg {
    fn get_id(&self) -> &Id {
        &self.id
    }
}

struct Command {
    args: Vec<Arg>,
}

impl Command {
    fn get_arguments(&self) -> impl Iterator<Item = &Arg> {
        self.args.iter()
    }

    fn find(&self, name: &Id) -> Option<&Arg> {
        self.get_arguments().find(|a| a.get_id() == name)
    }
}

struct Matcher {
    keys: Vec<Id>,
    explicit: Vec<bool>,
}

impl Matcher {
    fn remove(&mut self, id: &Id) {
        if let Some(i) = self.keys.iter().position(|k| k == id) {
            self.keys.remove(i);
            self.explicit.remove(i);
        }
    }

    fn contains(&self, id: &Id) -> bool {
        self.keys.iter().any(|k| k == id)
    }

    fn args(&self) -> impl Iterator<Item = (&Id, &bool)> {
        self.keys.iter().zip(self.explicit.iter())
    }
}

struct Parser<'c> {
    cmd: &'c Command,
    required: Vec<Id>,
}

impl<'c> Parser<'c> {
    fn remove_overrides(&self, arg: &Arg, matcher: &mut Matcher) {
        for override_id in &arg.overrides {
            matcher.remove(override_id);
        }
        let mut transitive = Vec::new();
        for overrider in self.cmd.get_arguments() {
            if overrider.overrides.contains(arg.get_id()) && matcher.contains(overrider.get_id()) {
                transitive.push(overrider.get_id());
            }
        }
        for overrider_id in transitive {
            matcher.remove(overrider_id);
        }
    }

    fn gather_requires(&mut self, matcher: &Matcher) {
        for (name, _) in matcher.args().filter(|(_, explicit)| **explicit) {
            if let Some(arg) = self.cmd.find(name) {
                for req in &arg.requires {
                    self.required.push(req.clone());
                }
            }
        }
    }
}

fn arg(id: &str, over: &[&str], req: &[&str]) -> Arg {
    Arg {
        id: Id(id.to_string()),
        overrides: over.iter().map(|s| Id(s.to_string())).collect(),
        requires: req.iter().map(|s| Id(s.to_string())).collect(),
    }
}

fn main() {
    let cmd = Command { args: vec![arg("a", &["b"], &["c"]), arg("b", &["a"], &[]), arg("c", &[], &["a"])] };
    let mut m = Matcher { keys: vec![Id("a".into()), Id("b".into()), Id("c".into())], explicit: vec![true, true, false] };
    let mut p = Parser { cmd: &cmd, required: Vec::new() };
    p.gather_requires(&m);
    p.remove_overrides(&cmd.args[0], &mut m);
    println!("{:?}", m.keys);
    println!("{:?}", p.required);
}
