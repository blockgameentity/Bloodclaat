use std::fmt::Write;
use std::sync::Arc;

pub fn run() -> String {
    let mut out = String::new();
    for p in [base::Proxy { id: 1, data: None }, base::Proxy { id: 2, data: Some(Arc::new(base::Numbered(7))) }] {
        writeln!(out, "{p:?} {}", p.data.as_ref().map_or(p.id, |d| d.event())).unwrap();
    }
    out
}
