#[derive(Clone)]
struct Command {
    name: String,
    aliases: Vec<String>,
}

struct App {
    subcommands: Vec<Command>,
}

impl App {
    fn subcommands(&self) -> std::slice::Iter<'_, Command> {
        self.subcommands.iter()
    }

    fn infer(&self, arg: &str) -> Option<&str> {
        let mut iter = self.subcommands().filter_map(|s| if s.name.starts_with(arg) { Some(s.name.as_str()) } else { s.aliases.iter().map(|a| a.as_str()).find(|a| a.starts_with(arg)) });
        let found = iter.next();
        if found.is_some() && iter.next().is_none() {
            return found;
        }
        None
    }
}

fn main() {
    let command = |name: &str, alias: &str| Command { name: name.to_string(), aliases: vec![alias.to_string()] };
    let app = App { subcommands: vec![command("test", "check"), command("build", "make"), command("bench", "time")] };
    for arg in ["te", "che", "b", "m", "z"] {
        println!("{arg}: {:?}", app.infer(arg));
    }
    println!("{}", app.subcommands().count());
}
