use std::collections::BTreeMap;
use std::process::Command;

fn main() {
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    files.insert("user".into(), "me".into());
    files.insert("key".into(), "k".into());
    if let (Some(user), Some(key)) = (files.get("user"), files.get("key")) {
        let status = Command::new("echo").args(["login", user, "--key", key]).status();
        println!("{}", status.is_ok_and(|s| s.success()));
        let all = vec![user.clone(), key.to_string()];
        let lent = [user.as_str(), "x"];
        println!("{all:?} {lent:?} {user}");
    }
}
