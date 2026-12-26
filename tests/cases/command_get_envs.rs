use std::process::Command;

fn show(cmd: &Command) {
    for (k, v) in cmd.get_envs() {
        println!("{k:?} {v:?}");
    }
    println!("{}", cmd.get_envs().any(|(k, _)| k == "VICTORY_LOG_FILE"));
}

fn main() {
    let mut cmd = Command::new("true");
    show(&cmd);
    cmd.env("ZED", "1").env("ALPHA", "2").env_remove("HOME").env("ZED", "a=b");
    show(&cmd);
    cmd.env_clear();
    cmd.env("VICTORY_LOG_FILE", "/x").env("B", "").env_remove("B");
    show(&cmd);
}
