//! What a `static` keeps once made, answered as `Option<&'static T>` or `&'static T`: a copy answers,
//! since Blood lends nothing from a slot.
use std::sync::{LazyLock, OnceLock};

struct Config {
    name: String,
    limit: u32,
}

fn config(limit: u32) -> Option<&'static Config> {
    static CONFIG: OnceLock<Option<Config>> = OnceLock::new();
    CONFIG
        .get_or_init(|| (limit > 0).then(|| Config { name: "first".to_string(), limit }))
        .as_ref()
}

fn path() -> Option<&'static str> {
    static PATH: OnceLock<Option<String>> = OnceLock::new();
    PATH.get_or_init(|| Some("/tmp/dump".to_string())).as_deref()
}

static TABLE: LazyLock<Option<Vec<u32>>> = LazyLock::new(|| Some(vec![3, 5, 8]));

fn table() -> Option<&'static Vec<u32>> {
    TABLE.as_ref()
}

fn name() -> &'static str {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| "held".to_string())
}

fn length(text: &str) -> usize {
    text.len()
}

pub fn run() -> String {
    let mut out = String::new();
    for limit in [7, 9] {
        if let Some(c) = config(limit) {
            out += &format!("{} {}\n", c.name, c.limit);
        }
    }
    if let Some(p) = path() {
        out += &format!("{p} {}\n", length(p));
    }
    out += &format!("{} {}\n", table().map_or(0, |t| t.len()), length(name()));
    out
}
