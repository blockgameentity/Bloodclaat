// An ordered map whose values are references to structs, walked by entry and by value, and taken apart.
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Arg {
    name: String,
    order: usize,
    about: Option<String>,
}

impl Arg {
    fn about(&self) -> &str {
        self.about.as_deref().unwrap_or("none")
    }
}

fn line(out: &mut String, arg: &Arg, last: bool) {
    out.push_str(&arg.name);
    out.push(if last { '\n' } else { ' ' });
}

fn listed(args: &[Arg], least: usize) -> String {
    let mut sorted = BTreeMap::new();
    for arg in args.iter().filter(|a| a.order >= least) {
        let key = (arg.order, arg.name.to_lowercase());
        sorted.insert(key, arg);
    }
    let mut out = String::new();
    for (i, (_, arg)) in sorted.iter().enumerate() {
        line(&mut out, arg, i + 1 == sorted.len());
    }
    for (key, arg) in &sorted {
        out.push_str(&format!("{key:?}={} ", arg.about()));
    }
    let longest = sorted.values().map(|a| a.name.len()).max().unwrap_or(0);
    out.push_str(&longest.to_string());
    for (_, arg) in sorted {
        out.push_str(&format!(" {}", arg.order));
    }
    out
}

pub fn run() -> String {
    let arg = |name: &str, order, about: Option<&str>| Arg { name: name.to_string(), order, about: about.map(str::to_string) };
    let args = [arg("Verbose", 2, None), arg("name", 1, Some("who")), arg("all", 2, Some("every")), arg("x", 0, None)];
    format!("{}\n{}\n{}", listed(&args, 0), listed(&args, 2), listed(&args, 9))
}
