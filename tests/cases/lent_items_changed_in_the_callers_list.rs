// A function given `x.iter_mut()` for an `impl IntoIterator<Item = &mut T>`, which changes each
// item as it looks for one, as clap's did_you_mean_flag builds each subcommand: the caller's list
// holds what was written.
struct Command {
    name: String,
    built: u32,
    subcommands: Vec<Command>,
}

impl Command {
    fn subcommands_mut(&mut self) -> impl Iterator<Item = &mut Command> {
        self.subcommands.iter_mut()
    }

    fn build(&mut self) {
        self.built += 1;
    }
}

fn flag<'a>(word: &str, rest: &[&str], subcommands: impl IntoIterator<Item = &'a mut Command>) -> Option<(usize, String)> {
    subcommands
        .into_iter()
        .filter_map(|subcommand| {
            subcommand.build();
            if !subcommand.name.contains(word) {
                return None;
            }
            let score = rest.iter().position(|x| *x == subcommand.name)?;
            Some((score, subcommand.name.clone()))
        })
        .min_by_key(|(x, _)| *x)
}

fn leaf(name: &str) -> Command {
    Command { name: name.to_string(), built: 0, subcommands: Vec::new() }
}

fn main() {
    let mut root = leaf("root");
    root.subcommands = vec![leaf("status"), leaf("start"), leaf("stop")];
    println!("{:?}", flag("sta", &["start", "status"], root.subcommands_mut()));
    println!("{:?}", flag("x", &[], root.subcommands.iter_mut()));
    for c in &root.subcommands {
        println!("{} {}", c.name, c.built);
    }
}
