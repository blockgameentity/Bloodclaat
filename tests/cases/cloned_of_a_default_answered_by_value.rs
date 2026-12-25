// A getter that lends what it holds or a `static` default, whose answer is cloned, as clap's
// Command::get_external_subcommand_value_parser.
#[derive(Clone)]
struct Parser {
    name: String,
    kind: u32,
}

struct Command {
    external: Option<Parser>,
    allowed: bool,
}

impl Command {
    fn parser(&self) -> Option<&Parser> {
        if !self.allowed {
            None
        } else {
            static DEFAULT: Parser = Parser { name: String::new(), kind: 7 };
            Some(self.external.as_ref().unwrap_or(&DEFAULT))
        }
    }
}

pub fn run() -> String {
    let mut out = String::new();
    for allowed in [false, true] {
        let command = Command { external: None, allowed };
        if let Some(mut found) = command.parser().cloned() {
            found.kind += 1;
            out.push_str(&format!("{}:{}", found.name.len(), found.kind));
        } else {
            out.push_str("none ");
        }
    }
    out
}
