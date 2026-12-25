//! A `Command` declared before it is made, as each arm makes its own.
use std::process::Command;

fn build(shell: bool, args: &[&str]) -> Command {
    let mut c;
    if shell {
        c = Command::new("sh");
        c.arg("-c");
    } else {
        c = Command::new("echo");
    }
    c.args(args);
    c
}

fn shown(c: &Command) -> String {
    format!("{:?} {:?}", c.get_program(), c.get_args().collect::<Vec<_>>())
}

pub fn run() -> String {
    shown(&build(true, &["a"])) + " " + &shown(&build(false, &["b", "c"]))
}
