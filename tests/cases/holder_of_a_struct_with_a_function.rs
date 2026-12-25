// A struct that keeps a `&mut` of one holding a function value, as clap's Parser does of its
// Command: the value goes in and comes back.
struct Command {
    deferred: Option<fn(u32) -> u32>,
    built: u32,
    names: Vec<String>,
}

struct Parser<'c> {
    cmd: &'c mut Command,
    seen: u32,
}

impl<'c> Parser<'c> {
    fn new(cmd: &'c mut Command) -> Self {
        Parser { cmd, seen: 0 }
    }

    fn run(&mut self, name: &str) {
        if let Some(f) = self.cmd.deferred {
            self.cmd.deferred = None;
            self.cmd.built = f(self.cmd.built);
        }
        self.cmd.names.push(name.to_string());
        self.seen += 1;
    }
}

fn twice(n: u32) -> u32 {
    n * 2
}

fn main() {
    let mut cmd = Command { deferred: Some(twice), built: 21, names: Vec::new() };
    {
        let mut p = Parser::new(&mut cmd);
        p.run("a");
        p.run("b");
        println!("{}", p.seen);
    }
    println!("{} {:?} {}", cmd.built, cmd.names, cmd.deferred.is_none());
}
