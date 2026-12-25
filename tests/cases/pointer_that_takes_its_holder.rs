// A struct that holds a pointer to a function of its own type, as clap's Command holds `deferred`:
// it is taken out, applied to the value, and the value is lent on as any other.
#[derive(Default)]
struct Command {
    deferred: Option<fn(Command) -> Command>,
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
        self.cmd.names.push(name.to_string());
        self.seen += 1;
    }
}

impl Command {
    fn build(&mut self) {
        if let Some(deferred) = self.deferred.take() {
            *self = deferred(std::mem::take(self));
        }
        self.built += 1;
    }

    fn parse(&mut self) -> u32 {
        self.build();
        let mut p = Parser::new(self);
        p.run("a");
        p.run("b");
        let seen = p.seen;
        self.names.len() as u32 + seen
    }
}

fn add(mut cmd: Command) -> Command {
    cmd.names.push("added".to_string());
    cmd
}

fn main() {
    let mut cmd = Command { deferred: Some(add), built: 0, names: Vec::new() };
    println!("{}", cmd.parse());
    println!("{}", cmd.parse());
    println!("{} {:?} {}", cmd.built, cmd.names, cmd.deferred.is_none());
    cmd.deferred = Some(|mut c| {
        c.names.push("closure".to_string());
        c
    });
    println!("{}", cmd.parse());
    println!("{} {:?}", cmd.built, cmd.names);
}
