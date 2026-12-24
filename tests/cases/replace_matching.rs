//! `replace` and `replacen` of the characters a set or a test matches.
fn main() {
    let s = "a\tb\nc d-é.e é";
    println!("{}", s.replace(['\t', '\n'], " "));
    println!("{}", s.replace([' ', '-', 'é'], "_+"));
    println!("{}", s.replace(|c: char| c.is_whitespace() || c == 'é', ""));
    println!("{}", s.replacen(['-', '.'], "::", 1));
    println!("{}", s.replacen(char::is_alphabetic, "?", 3));
    println!("[{}]", "".replace(['a'], "b"));
}
