// What the crate cpp_demangle makes of each line of standard input, in the form of main.blood.
use std::io::BufRead;

fn main() {
    let mut out = String::new();
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("a line of text");
        let text = match cpp_demangle::Symbol::new(line.as_str()) {
            Ok(symbol) => symbol.demangle().unwrap_or_else(|_| "!fmt".to_string()),
            Err(_) => "!parse".to_string(),
        };
        out.push_str(&format!("{line}\t{text}\n"));
    }
    eprint!("{out}\n");
}
