//! A map from lent text to lists of loans, filled with `entry(..).or_default().push(..)`.
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Command {
    pub group: Option<String>,
    pub exec: Vec<String>,
}

pub struct Hub {
    pub commands: BTreeMap<String, Command>,
}

impl Hub {
    pub fn groups(&self) -> BTreeMap<&str, Vec<(&str, &Command)>> {
        let mut groups: BTreeMap<&str, Vec<_>> = BTreeMap::new();
        for (name, cmd) in &self.commands {
            groups.entry(cmd.group.as_deref().unwrap_or("Commands")).or_default().push((name.as_str(), cmd));
        }
        groups
    }
}

pub fn run() -> String {
    let mut commands = BTreeMap::new();
    for (name, group) in [("b", Some("Fleet")), ("a", None), ("c", Some("Fleet")), ("d", None)] {
        commands.insert(name.to_string(), Command { group: group.map(String::from), exec: vec![name.repeat(2)] });
    }
    let hub = Hub { commands };
    let mut out = String::new();
    for (group, cmds) in hub.groups() {
        out.push_str(group);
        for (name, cmd) in cmds {
            out.push_str(&format!(" {name}={}", cmd.exec[0]));
        }
        out.push(';');
    }
    out
}
