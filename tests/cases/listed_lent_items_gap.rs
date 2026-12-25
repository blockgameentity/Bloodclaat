//@ gap: an iterator of `&mut` given to a function, other than a list's own
pub struct Command {
    pub built: u32,
}

impl Command {
    fn build(&mut self) -> u32 {
        self.built += 1;
        self.built
    }
}

pub fn flag<'a>(subcommands: impl IntoIterator<Item = &'a mut Command>) -> u32 {
    subcommands.into_iter().map(|c| c.build()).sum()
}

pub fn all(commands: &mut Vec<Command>) -> u32 {
    flag(commands.iter_mut().filter(|c| c.built == 0))
}

pub fn run() -> String {
    "ran\n".to_string()
}
