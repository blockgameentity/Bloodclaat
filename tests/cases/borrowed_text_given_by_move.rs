//! A borrowed string handed to a call that keeps it: `then_some` and `entry(..).or_default()`.
use std::collections::HashMap;

struct Side {
    verdict: String,
    role: String,
}

fn verdict(r: &Side) -> Option<&str> {
    (!r.verdict.is_empty()).then_some(r.verdict.as_str())
}

fn roles(all: &[Side]) -> String {
    let mut by: HashMap<&str, Vec<&str>> = HashMap::new();
    for s in all {
        by.entry(s.role.as_str()).or_default().push(s.verdict.as_str());
    }
    let mut v: Vec<String> = by.into_iter().map(|(role, names)| format!("{role} = {}", names.join("/"))).collect();
    v.sort();
    v.join("; ")
}

pub fn run() -> String {
    let all = vec![
        Side { verdict: "a".to_string(), role: "job".to_string() },
        Side { verdict: String::new(), role: "job".to_string() },
    ];
    let mut out = String::new();
    for s in &all {
        out += verdict(s).unwrap_or("none");
        out.push('\n');
    }
    out += &roles(&all);
    out
}
