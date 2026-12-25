//! `join` of an array of strings that a constant or a local holds, written into a text.

const COLUMNS: [&str; 3] = ["a", "b", "c"];

pub fn run() -> String {
    let own = [String::from("d"), String::from("e")];
    let head = format!("{}\n", COLUMNS.join("\t"));
    format!("{head}{} {} {}", own.join("-"), COLUMNS.concat(), own.concat())
}
