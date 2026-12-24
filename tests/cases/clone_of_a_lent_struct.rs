#[derive(Clone, Default)]
struct Help(String);

impl Help {
    fn shout(&mut self) {
        self.0 = self.0.to_uppercase();
    }
}

struct Command {
    about: Option<Help>,
}

impl Command {
    fn about(&self) -> Option<&Help> {
        self.about.as_ref()
    }
}

fn push(into: &mut Vec<String>, help: Help) {
    into.push(help.0);
}

fn write(cmd: &Command, into: &mut Vec<String>) {
    let about = cmd.about();
    if let Some(output) = about {
        let mut output = output.clone();
        output.shout();
        push(into, output);
    }
}

fn main() {
    let cmd = Command { about: Some(Help("usage".to_string())) };
    let mut into = Vec::new();
    write(&cmd, &mut into);
    write(&cmd, &mut into);
    println!("{:?} {}", into, cmd.about().map_or("", |h| h.0.as_str()));
    let hooks = lent::Hooks { first: Some(lent::Hook("hook".to_string(), None)) };
    println!("{}", hooks.name_len());
}

// One that holds a function is left as `clone` alone has it: Blood lends what is copied of it.
mod lent {
    #[derive(Clone)]
    pub struct Hook(pub String, pub Option<fn(u8) -> u8>);

    pub struct Hooks {
        pub first: Option<Hook>,
    }

    impl Hooks {
        fn first(&self) -> Option<&Hook> {
            self.first.as_ref()
        }

        pub fn name_len(&self) -> usize {
            match self.first() {
                Some(hook) => {
                    let copy = hook.clone();
                    copy.0.len()
                }
                None => 0,
            }
        }
    }
}
