//! `CommandExt::exec`: the program becomes the command, or goes on with the reason it could not.
use std::os::unix::process::CommandExt;
use std::process::Command;

fn main() {
    let missing = Command::new("no-such-program-here").arg("x").exec();
    println!("{:?} {missing}", missing.kind());
    let nul = Command::new("echo").arg("a\0b").exec();
    println!("{:?} {nul}", nul.kind());
    let folder = Command::new("echo").current_dir("/no/such/folder").exec();
    println!("{:?} {folder}", folder.kind());
    println!("before");
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg("echo \"$ONE ${HOME-nohome} $0 $1\"; pwd; exit 7");
    cmd.args(["zero", "a b"]).env("ONE", "1").env_remove("HOME").current_dir("/");
    let failed = cmd.exec();
    println!("not reached: {failed}");
}
