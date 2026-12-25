use dep::*;
use std::ffi::OsString;

pub fn run() -> String {
    let mut out = Vec::new();
    let raw = Raw::new(vec![OsString::from("a"), OsString::from("b"), OsString::from("c")]);
    let mut at = raw.cursor();
    let rest: Vec<OsString> = raw.remaining(&mut at).map(OsString::from).collect();
    out.push(format!("{}", rest.len()));
    out.push(format!("{}", raw.remaining(&mut at).count()));
    let mut at = raw.cursor();
    for x in raw.remaining(&mut at) {
        out.push(x.to_string_lossy().into_owned());
    }
    out.push(raw.display().to_string());
    out.push(format!("[{}]", raw.display()));
    let c = Cmd::new(vec![("x".to_string(), true), ("y".to_string(), false)]);
    out.push(format!("{}", c.get_all_aliases().any(|a| a == "y")));
    let all: Vec<&str> = c.get_all_aliases().collect();
    out.push(all.join(","));
    out.push(c.get_all_aliases().map(|a| a.len()).sum::<usize>().to_string());
    out.join(" ")
}
