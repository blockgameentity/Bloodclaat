//! A walk answered as `impl Iterator`, held in a local and chained in a `flat_map`, and a list chained after one.

struct Command {
    name: String,
    aliases: Vec<(String, bool)>,
    requires: Vec<(u32, String)>,
    subs: Vec<Command>,
}

impl Command {
    fn all_aliases(&self) -> impl Iterator<Item = &str> + '_ {
        self.aliases.iter().map(|a| a.0.as_str())
    }

    fn all_names(&self) -> impl Iterator<Item = &str> + '_ {
        self.subs.iter().flat_map(|sc| {
            let name = sc.name.as_str();
            let aliases = sc.all_aliases();
            std::iter::once(name).chain(aliases)
        })
    }

    fn find(&self, key: &str) -> Option<&Command> {
        self.subs.iter().find(|c| c.name == key)
    }

    fn required(&self, used: &[String]) -> Vec<String> {
        used.iter()
            .filter_map(|key| self.find(key))
            .flat_map(|c| c.requires.iter().map(|item| &item.1))
            .filter(|key| !used.contains(key))
            .chain(used.iter())
            .cloned()
            .collect()
    }
}

fn leaf(name: &str, alias: &str, need: &str) -> Command {
    Command {
        name: name.to_string(),
        aliases: vec![(alias.to_string(), true)],
        requires: vec![(1, need.to_string())],
        subs: Vec::new(),
    }
}

fn main() {
    let top = Command {
        name: "top".to_string(),
        aliases: Vec::new(),
        requires: Vec::new(),
        subs: vec![leaf("add", "a", "rm"), leaf("rm", "r", "ls")],
    };
    let names: Vec<&str> = top.all_names().collect();
    println!("{names:?}");
    println!("{}", top.all_names().any(|n| n == "r"));
    let used = vec!["add".to_string(), "rm".to_string()];
    println!("{:?}", top.required(&used));
}
