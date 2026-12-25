// A getter that answers an iterator over a field, written out at the call: it walks the caller's own
// field, not a copy moved out of it (clap's args_mut and get_subcommands_mut).
struct Keys {
    args: Vec<u32>,
}

struct Command {
    keys: Keys,
}

impl Keys {
    fn args_mut(&mut self) -> impl Iterator<Item = &mut u32> {
        self.args.iter_mut()
    }
}

fn bump(c: &mut Command) -> u32 {
    for a in c.keys.args_mut() {
        *a += 10;
    }
    c.keys.args.iter().sum()
}

impl Command {
    fn keys_mut(&mut self) -> impl Iterator<Item = &mut u32> {
        self.keys.args.iter_mut()
    }

    fn walk(&mut self) {
        for a in self.keys_mut() {
            *a *= 2;
        }
    }

    fn build(&mut self) -> u32 {
        for a in self.keys.args_mut() {
            *a += 1;
        }
        self.keys.args.iter().sum()
    }
}

fn main() {
    let mut c = Command { keys: Keys { args: vec![1, 2] } };
    println!("{} {}", c.build(), bump(&mut c));
    c.walk();
    println!("{:?}", c.keys.args);
}
