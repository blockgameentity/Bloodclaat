use std::borrow::Borrow;
use std::str::FromStr;

#[derive(Debug)]
struct Level(u8);

impl FromStr for Level {
    type Err = String;
    fn from_str(s: &str) -> Result<Level, String> {
        match s {
            "info" => Ok(Level(1)),
            "debug" => Ok(Level(2)),
            _ => Err(format!("unknown level {s}")),
        }
    }
}

struct Name {
    text: String,
}

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        &self.text
    }
}

fn show(r: Result<Level, String>) {
    match r {
        Ok(l) => println!("level {}", l.0),
        Err(e) => println!("{e}"),
    }
}

fn main() {
    show(Level::from_str("info"));
    show("debug".parse::<Level>());
    let owned = String::from("trace");
    show(owned.parse());
    let n = Name { text: String::from("root") };
    let s: &str = n.borrow();
    println!("{s} {}", s.len());
}
