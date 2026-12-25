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
    let all = picked::All { here: vec![picked::Seen("a".to_string(), 2), picked::Seen("b".to_string(), 1)], parent: vec![picked::Seen("c".to_string(), 3)] };
    let mut kept = Vec::new();
    all.update(&mut kept);
    println!("{} {} {}", kept[0].0, kept[1].0, all.here.len() + all.parent.len());
    let mut pairs = paired::All { here: vec![(5, paired::Seen("p".to_string(), 1))] };
    let mut out = Vec::new();
    pairs.copy_into(&mut out);
    pairs.copy_into(&mut out);
    println!("{} {} {} {}", out[0].1, out[1].1, out[1].0, pairs.here[0].1 .1);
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

// And one picked by a branch between two lent ones, cloned at the end, as clap's global values.
mod picked {
    #[derive(Clone, Default)]
    pub struct Seen(pub String, pub u64);

    pub struct All {
        pub here: Vec<Seen>,
        pub parent: Vec<Seen>,
    }

    impl All {
        pub fn update(&self, into: &mut Vec<Seen>) {
            for i in 0..2 {
                let Some(mine) = self.here.get(i) else { continue };
                let chosen = if let Some(theirs) = self.parent.get(i) {
                    if theirs.1 > mine.1 {
                        theirs
                    } else {
                        mine
                    }
                } else {
                    mine
                }
                .clone();
                keep(into, chosen);
            }
        }
    }

    fn keep(into: &mut Vec<Seen>, seen: Seen) {
        into.push(seen);
    }
}

// And one bound out of a pair that is lent to be written, as clap's propagated values.
mod paired {
    #[derive(Clone, Default)]
    pub struct Seen(pub String, pub u64);

    pub struct All {
        pub here: Vec<(u64, Seen)>,
    }

    impl All {
        pub fn copy_into(&mut self, into: &mut Vec<Seen>) {
            for (count, seen) in self.here.iter_mut().map(|p| (&p.0, &mut p.1)) {
                let _ = count;
                into.push(seen.clone());
            }
        }
    }
}
