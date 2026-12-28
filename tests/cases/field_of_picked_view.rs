//! A field of a reference that came out of a `?`, a `match` or another local, lent before another argument.
use std::collections::BTreeMap;

#[derive(Debug, Default)]
struct Inner {
    path: String,
}

#[derive(Debug, Default)]
struct Node {
    ssh: String,
    sleeps: bool,
    inner: Inner,
    tags: Vec<String>,
}

struct Config {
    me: Node,
    nodes: BTreeMap<String, Node>,
}

impl Config {
    fn node(&self, name: &str) -> Result<&Node, String> {
        self.nodes.get(name).ok_or_else(|| format!("no node {name}"))
    }
}

impl Inner {
    fn under(&self, name: &str) -> String {
        format!("{}/{name}", self.path)
    }
}

fn forward(dest: &str, program: &str, args: &[String], tty: bool) -> Result<usize, String> {
    if dest.is_empty() {
        return Err(format!("{program}: nowhere to go"));
    }
    println!("{dest} {program} {args:?} {tty}");
    Ok(args.len())
}

fn rollback(cfg: &Config, name: &str) -> Result<usize, String> {
    let target = cfg.node(name)?;
    if target.sleeps {
        println!("waking {name}");
    }
    forward(&target.ssh, "tool", &["deploy".into(), "--rollback".into()], true)
}

fn deep(cfg: &Config, name: &str) -> Option<String> {
    let node = cfg.nodes.get(name)?;
    Some(node.inner.under("bin"))
}

fn starts(cfg: &Config, name: &str) -> bool {
    let node = match cfg.nodes.get(name) {
        Some(n) => n,
        None => return cfg.me.ssh.is_empty(),
    };
    node.ssh.starts_with("desu")
}

fn again(cfg: &Config) -> usize {
    let first = &cfg.me;
    let node = first;
    forward(&node.ssh, "x", &node.tags, false).unwrap_or(0)
}

fn address<'a>(cfg: &'a Config, name: &str) -> Result<&'a str, String> {
    let node = cfg.node(name)?;
    if node.sleeps {
        return Err("asleep".to_string());
    }
    Ok(&node.ssh)
}

fn main() {
    let mut nodes = BTreeMap::new();
    for (name, sleeps) in [("a", true), ("b", false)] {
        let inner = Inner { path: format!("/{name}") };
        nodes.insert(name.to_string(), Node { ssh: format!("desu@{name}"), sleeps, inner, tags: vec![] });
    }
    nodes.insert("lost".to_string(), Node::default());
    let me = Node { ssh: "me".to_string(), tags: vec!["t".to_string()], ..Node::default() };
    let cfg = Config { me, nodes };
    for name in ["a", "b", "c", "lost"] {
        println!("{:?} {:?} {}", rollback(&cfg, name), deep(&cfg, name), starts(&cfg, name));
        println!("{:?}", address(&cfg, name));
    }
    println!("{}", again(&cfg));
}
