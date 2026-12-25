// The text of a Cow another crate answers as `impl Display`, as clap_lex's ParsedArg::display, is text.
use std::ffi::OsStr;

fn keep(arg: String, out: &mut Vec<String>) {
    out.push(arg);
}

pub fn run() -> String {
    let parsed = lex::Parsed { inner: OsStr::new("--jobs") };
    let mut out = Vec::new();
    keep(parsed.display().to_string(), &mut out);
    format!("{} {} {}", out.join(","), parsed.display(), lex::borrowed("x"))
}
