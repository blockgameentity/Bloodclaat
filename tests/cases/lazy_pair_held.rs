//! An iterator held as a value whose item is a pair with a loan of the item it was read from, as
//! the one clap's `Parser::parse_long_arg` searches the long flags with.

#[derive(Clone)]
struct Arg {
    long: Option<String>,
    help: String,
}

struct Command {
    args: Vec<Arg>,
}

impl Command {
    fn find(&self, wanted: &str) -> Option<(&str, String)> {
        let mut iter = self.args.clone().into_iter().filter_map(|a| {
            if a.long.as_deref().is_some_and(|l| l.starts_with(wanted)) {
                return Some(a.help.clone());
            }
            None
        });
        iter.next().map(|h| ("first", h))
    }

    fn all(&self) -> impl Iterator<Item = &Arg> {
        self.args.iter()
    }

    fn longs(&self, wanted: &str) -> Vec<String> {
        let mut iter = self.all().filter_map(|a| {
            if let Some(long) = a.long.as_deref() {
                if long.starts_with(wanted) {
                    return Some((long, a));
                }
            }
            None
        });
        let mut out = Vec::new();
        if let Some((name, arg)) = iter.next() {
            out.push(format!("{name}={}", arg.help));
        }
        if let Some((name, _)) = iter.next() {
            out.push(name.to_string());
        }
        out
    }
}

pub fn run() -> String {
    let c = Command {
        args: vec![
            Arg { long: Some("verbose".to_string()), help: "more".to_string() },
            Arg { long: None, help: "none".to_string() },
            Arg { long: Some("version".to_string()), help: "which".to_string() },
        ],
    };
    format!("{:?} {:?} {:?}", c.find("ver"), c.longs("ver"), c.longs("x"))
}
