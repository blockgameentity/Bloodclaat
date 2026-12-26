//! `Command::args` given what is left of an iterator after its first item.
use std::process::Command;

pub fn run() -> String {
    let line = "printf  %s-%s one ".to_string();
    let mut words = line.split_whitespace();
    let program = words.next().unwrap();
    let out = Command::new(program).args(words).arg("two").output().unwrap();
    String::from_utf8(out.stdout).unwrap()
}
