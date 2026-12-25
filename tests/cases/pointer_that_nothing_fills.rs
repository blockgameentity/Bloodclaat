// A struct with a pointer to a function of its own type that the program never gives one, as clap's
// Command holds `deferred` where no subcommand is deferred.
#[derive(Default)]
struct Command {
    deferred: Option<fn(Command) -> Command>,
    built: u32,
}

impl Command {
    fn build(&mut self) {
        if let Some(deferred) = self.deferred.take() {
            *self = deferred(std::mem::take(self));
        }
        self.built += 1;
    }
}

fn main() {
    let mut cmd = Command { deferred: None, built: 0 };
    cmd.build();
    cmd.build();
    println!("{} {}", cmd.built, cmd.deferred.is_none());
}
