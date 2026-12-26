// A pair with a borrowed struct in it, which one branch lends and another takes from a stepped chain.
struct Arg {
    long: String,
    aliases: Vec<String>,
    count: u32,
}

struct Command {
    args: Vec<Arg>,
    infer: bool,
}

impl Command {
    fn get(&self, name: &str) -> Option<&Arg> {
        self.args.iter().find(|a| a.long == name)
    }

    fn parse(&self, name: &str) -> String {
        let arg = if let Some(arg) = self.get(name) {
            Some((name, arg))
        } else if self.infer {
            let mut iter = self.args.iter().filter_map(|a| {
                if a.long.starts_with(name) {
                    return Some((a.long.as_str(), a));
                }
                a.aliases
                    .iter()
                    .find_map(|alias| alias.starts_with(name).then(|| (alias.as_str(), a)))
            });
            iter.next().filter(|_| iter.next().is_none())
        } else {
            None
        };
        if let Some((long, arg)) = arg {
            format!("{long}:{}:{}", arg.long, arg.count)
        } else {
            String::from("none")
        }
    }
}

pub fn run() -> String {
    let mut command = Command {
        args: vec![
            Arg { long: "verbose".into(), aliases: vec!["loud".into()], count: 1 },
            Arg { long: "version".into(), aliases: vec![], count: 2 },
        ],
        infer: false,
    };
    let mut out = String::new();
    for infer in [false, true] {
        command.infer = infer;
        for name in ["verbose", "verb", "ver", "lo", "x"] {
            out.push_str(&command.parse(name));
            out.push(' ');
        }
    }
    out
}
