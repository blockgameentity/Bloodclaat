use std::fmt::Write as _;
use std::io::Write as _;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, Stdio};

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn shell(script: &str) -> Command {
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg(script);
    cmd
}

pub fn run() -> String {
    let mut out = String::new();
    let got = Command::new("echo").args(["a", "b c"]).output().unwrap();
    writeln!(out, "{} {:?} {:?}", got.status.success(), text(&got.stdout), got.stderr.len()).unwrap();

    let got = shell("echo out; echo err >&2; exit 3").output().unwrap();
    writeln!(out, "{} {:?} {:?} {}", got.status, got.status.code(), got.status.signal(), got.status.success()).unwrap();
    writeln!(out, "{:?} {:?} {:?}", text(&got.stdout), text(&got.stderr), got.status).unwrap();

    let status = shell("kill -9 $$").status().unwrap();
    writeln!(out, "{status} / {status:?} {:?} {:?}", status.code(), status.signal()).unwrap();

    let mut cmd = shell("echo \"$ONE ${HOME-nohome}\"; pwd");
    cmd.env("ONE", "1").env_remove("HOME").current_dir("/");
    writeln!(out, "{:?}", text(&cmd.output().unwrap().stdout)).unwrap();
    let got = Command::new("env").env_clear().env("B", "2").env("A", "1").env("B", "3").output().unwrap();
    let mut lines: Vec<String> = text(&got.stdout).lines().map(str::to_string).collect();
    lines.sort();
    writeln!(out, "{lines:?}").unwrap();

    let mut child = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(b"through ").unwrap();
    writeln!(input, "cat {}", 7).unwrap();
    drop(input);
    let got = child.wait_with_output().unwrap();
    writeln!(out, "{:?} {}", text(&got.stdout), got.status).unwrap();

    // Much on both pipes at once must not stall either.
    let got = shell("i=0; while [ $i -lt 3000 ]; do echo 0123456789012345678901234567890; echo abc >&2; i=$((i+1)); done").output().unwrap();
    writeln!(out, "{} {}", got.stdout.len(), got.stderr.len()).unwrap();

    let mut child = Command::new("sleep").arg("30").stdout(Stdio::null()).spawn().unwrap();
    writeln!(out, "{} {:?}", child.id() > 0, child.try_wait().unwrap()).unwrap();
    child.kill().unwrap();
    let ended = child.wait().unwrap();
    writeln!(out, "{ended} {} {:?}", child.kill().is_ok(), child.try_wait().unwrap()).unwrap();

    match Command::new("no-such-program-here").status() {
        Ok(_) => out.push_str("ran"),
        Err(e) => writeln!(out, "{e} {:?}", e.kind()).unwrap(),
    }
    if let Err(e) = Command::new("/etc/hostname").arg("x").status() {
        writeln!(out, "{:?}", e.kind()).unwrap();
    }
    match Command::new("echo").arg("a\0b").output() {
        Ok(_) => out.push_str("ran"),
        Err(e) => writeln!(out, "{e} {:?}", e.kind()).unwrap(),
    }
    let mut group = shell("ps -o pgid= $$ 2>/dev/null | tr -d ' '; echo $$");
    group.process_group(0);
    let got = text(&group.output().unwrap().stdout);
    let lines: Vec<&str> = got.lines().collect();
    writeln!(out, "own group {}", lines.len() < 2 || lines[0] == lines[1]).unwrap();
    // A closed pipe is an error, not the end of this program.
    let mut child = Command::new("true").stdin(Stdio::piped()).spawn().unwrap();
    child.wait().unwrap();
    writeln!(out, "after {:?}", child.stdin.is_none()).unwrap();
    out
}

fn main() {
    print!("{}", run());
}
