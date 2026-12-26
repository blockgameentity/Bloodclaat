//@ gaps-in: memchr
//@ gaps-in: serde
//@ gaps-in: serde_core
//@ gaps-in: serde_json
//@ gaps-in: itoa
//@ gaps-in: zmij
//! serde_json's `to_value` is given what is behind two borrows, a `String`, a text, a list and a
//! struct: each `&T` hands `serialize` on to its `T`, which answers. So does `json!`, which borrows
//! what it is given once more.
use serde::Serialize;
use serde_json::{json, to_value};

#[derive(Serialize)]
struct Line {
    text: String,
    at: u32,
    words: Vec<String>,
}

fn state(job: &String, lines: &Vec<Line>) -> serde_json::Value {
    json!({ "job": job, "lines": lines })
}

struct Request<'a> {
    title: &'a str,
    artist: &'a String,
    lines: &'a Vec<Line>,
    first: Option<&'a Line>,
    names: Option<Vec<&'a str>>,
}

impl Request<'_> {
    fn body(&self) -> serde_json::Value {
        json!({ "title": self.title, "artist": self.artist, "lines": self.lines, "first": self.first, "in": { "names": self.names } })
    }
}

/// Three borrows, one of which is read through before the call.
fn at_of(line: &&&Line) -> u32 {
    let one: &Line = **line;
    one.at + (***line).at + line.at
}

/// What a function answers is its own, also where it was given a borrowed field.
fn quoted(s: &String) -> String {
    format!("<{s}>")
}

impl Request<'_> {
    fn quoted(&self) -> Vec<String> {
        let first = quoted(self.artist);
        vec![first, quoted(&self.artist)]
    }
    fn long(&self) -> bool {
        self.artist.len() > 3
    }
}

fn main() {
    let owned = String::from("two \"2\"");
    let text = "one";
    let list = vec![1u8, 2, 3];
    let names = vec![String::from("a"), String::from("b")];
    let line = Line { text: String::from("la"), at: 7, words: names.clone() };
    println!("{}", to_value(&&owned).unwrap());
    println!("{}", to_value(&&text).unwrap());
    println!("{}", to_value(&text).unwrap());
    println!("{}", to_value(&&list).unwrap());
    println!("{}", to_value(&&names).unwrap());
    println!("{}", to_value(&&line).unwrap());
    println!("{}", to_value(&&&owned).unwrap());
    println!("{}", to_value(&&&line).unwrap());

    for name in names.iter().filter(|n| **n != "a") {
        println!("{} {}", json!(name), json!(&name));
    }
    println!("{}", at_of(&&&line));
    let none: Vec<Line> = Vec::new();
    let request = Request { title: text, artist: &owned, lines: &none, first: Some(&line), names: Some(vec!["x", "y"]) };
    println!("{}", request.body());
    println!("{:?} {}", request.quoted(), request.long());
    println!("{}", state(&owned, &vec![line]));
    println!("{owned} {text} {list:?} {names:?}");
}
