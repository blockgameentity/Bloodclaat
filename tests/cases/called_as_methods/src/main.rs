// What stands for std's types is called as in Rust, by a method: a command, its child and how that ended. By its path where the value is
// made on the spot or taken out by a `match`, and where the function itself is given. A type of the program with methods of those names keeps its own.
//@ file-has: main.blood quiet.args([
//@ file-has: main.blood rt.Command.new("sh")
//@ file-has: main.blood .success()
//@ file-has: main.blood this.cmd.arg(
//@ file-lacks: main.blood command_arg
//@ file-lacks: main.blood child_close
use std::io::{Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};

struct Plan {
    cmd: Command,
    all: Vec<String>,
}

impl Plan {
    fn new(script: &str) -> Plan {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(script).arg("name");
        Plan { cmd, all: Vec::new() }
    }

    fn args(&mut self, more: &[&str]) {
        for m in more {
            self.cmd.arg(m);
            self.all.push(m.to_uppercase());
        }
    }

    fn output(&mut self) -> String {
        let out = self.cmd.output().expect("it runs");
        format!("{} {:?} {}", String::from_utf8_lossy(&out.stdout).trim(), out.status.code(), self.all.join("+"))
    }
}

trait Loud {
    fn success(&self) -> String;
}

impl Loud for Plan {
    fn success(&self) -> String {
        format!("{} said", self.all.len())
    }
}

fn started(input: &str) -> std::io::Result<Child> {
    let mut child = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    if let Some(mut to) = child.stdin.take() {
        to.write_all(input.as_bytes())?;
    }
    Ok(child)
}

fn ended(child: &mut Child) -> std::io::Result<(String, bool)> {
    let mut said = String::new();
    child.stdout.as_mut().unwrap().read_to_string(&mut said)?;
    Ok((said, child.wait()?.success()))
}

fn all_well(all: &[ExitStatus]) -> usize {
    all.iter().filter(|s| s.success()).count()
}

fn main() -> std::io::Result<()> {
    let mut quiet = Command::new("sh");
    quiet.args(["-c", "exit 3"]).env("A", "b").stderr(Stdio::null());
    let status = quiet.status()?;
    println!("{:?} {}", status.code(), status.success());

    let mut plan = Plan::new("echo \"rt.child_wait(mut c) $1 $2\"; exit 4");
    plan.args(&["one", "two"]);
    println!("{} / {}", plan.output(), plan.success());

    let mut child = started("fed")?;
    println!("{:?}", ended(&mut child)?);

    let mut plans = vec![Plan::new("exit 0"), Plan::new("exit 1")];
    let mut ends = Vec::new();
    for p in plans.iter_mut() {
        ends.push(p.cmd.status()?);
    }
    ends.push(Command::new("true").status()?);
    println!("{} of {}", all_well(&ends), ends.len());
    println!("{}", if plans[1].cmd.status()?.success() { "well" } else { "not well" });
    println!("{:?}", Command::new("sh").arg("-c").arg("kill -9 $$").status()?.code());
    Ok(())
}
