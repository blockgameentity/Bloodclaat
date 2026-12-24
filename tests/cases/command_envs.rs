use std::collections::BTreeMap;
use std::process::Command;

fn vars(extra: bool) -> Vec<(&'static str, String)> {
    let mut v = vec![("SECOND", String::from("two"))];
    if extra {
        v.push(("THIRD", String::from("three")));
    }
    v
}

fn main() {
    let first: Option<&str> = Some("one");
    let none: Option<String> = None;
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg("echo $FIRST $SECOND $THIRD $FOURTH $FIFTH");
    cmd.envs(first.map(|v| ("FIRST", v)));
    cmd.envs(none.as_ref().map(|v| ("FIFTH", v)));
    cmd.envs(vars(true));
    let mut table = BTreeMap::new();
    table.insert(String::from("FOURTH"), String::from("four"));
    cmd.envs(&table);
    print!("{}", String::from_utf8_lossy(&cmd.output().unwrap().stdout));
    let status = Command::new("sh")
        .envs([("A", "3")])
        .args(["-c", "exit $A"])
        .status()
        .unwrap();
    println!("{:?} {}", status.code(), table.len());
}
