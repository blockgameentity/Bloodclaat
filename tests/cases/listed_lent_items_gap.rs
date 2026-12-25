//@ gap: an iterator of `&mut` taken as a list, whose items a closure changes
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

pub fn run() -> String {
    "ran\n".to_string()
}
