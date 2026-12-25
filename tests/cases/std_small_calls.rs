//! `Ord::clamp` on a `Duration`, `str::parse` handed to `map`, `Command::get_args`, and what a
//! `BufReader` reads from, written to and asked through it.
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::time::Duration;

fn clamped(ms: u64) -> Duration {
    Duration::from_millis(ms).clamp(Duration::from_millis(5), Duration::from_millis(250))
}

fn numbers(text: &str) -> Result<Vec<f32>, std::num::ParseFloatError> {
    text.split(',').map(str::parse).collect::<Result<_, _>>()
}

fn command() -> String {
    let mut c = Command::new("tool");
    c.args(["exec", "-u", "me"]).arg("").arg("a b").arg("x\0y");
    let all: Vec<_> = c.get_args().collect();
    let first: Vec<_> = c.get_args().take(3).collect();
    format!("{:?} {all:?} {first:?} {}", c.get_program(), c.get_args().count())
}

struct Monitor(BufReader<UnixStream>);

impl Monitor {
    fn issue(&mut self, what: &str) -> std::io::Result<()> {
        writeln!(self.0.get_mut(), "{{{what}}}")
    }
}

fn talk() -> std::io::Result<String> {
    let (near, far) = UnixStream::pair()?;
    let mut monitor = Monitor(BufReader::new(near));
    monitor.issue("one")?;
    let mut there = BufReader::new(far);
    let mut line = String::new();
    there.read_line(&mut line)?;
    writeln!(there.get_mut(), "back")?;
    let timeout = monitor.0.get_ref().set_read_timeout(Some(Duration::from_secs(5))).is_ok();
    monitor.0.read_line(&mut line)?;
    Ok(format!("{line:?} {timeout:?}"))
}

fn borrowed() -> std::io::Result<String> {
    let (near, far) = UnixStream::pair()?;
    writeln!(&far, "first")?;
    let mut line = String::new();
    BufReader::new(&near).read_line(&mut line)?;
    writeln!(&far, "second")?;
    let mut reader = BufReader::new(&near);
    reader.read_line(&mut line)?;
    writeln!(&near, "reply")?;
    BufReader::new(&far).read_line(&mut line)?;
    Ok(line)
}

pub fn run() -> String {
    let mut out = format!("{:?} {:?} {:?}", clamped(1), clamped(40), clamped(900));
    out += &format!("\n{:?} {}", numbers("1,2.5,-3"), numbers("1,no").is_err());
    out += &format!("\n{}", command());
    out += &format!("\n{}", talk().unwrap());
    out += &format!("\n{:?}", borrowed().unwrap());
    out
}
