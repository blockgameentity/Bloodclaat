// A `Result` that is made of an `Option`, or with another error, only for `?` to leave by: the arm that has the error returns it, and
// no `let` names the whole with its type. The error is worked out where it was, and only then.
use std::fmt;

struct Shown {
    at: usize,
    of: String,
}

impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.of, self.at)
    }
}

#[derive(Debug)]
enum Fault {
    Said(String),
    Missing(usize),
}

impl From<String> for Fault {
    fn from(s: String) -> Self {
        println!("made of {s}");
        Fault::Said(s)
    }
}

fn found(all: &[u32], at: usize) -> Option<u32> {
    println!("look at {at}");
    all.get(at).copied()
}

fn read(all: &[u32], at: usize) -> Result<u32, Shown> {
    println!("read {at}");
    all.get(at).copied().ok_or_else(|| Shown { at, of: "nothing".to_owned() })
}

fn told(all: &[u32], at: usize) -> Result<u32, String> {
    let n = found(all, at).ok_or_else(|| {
        println!("no {at}");
        format!("no item {at}")
    })?;
    let m = read(all, at + 1).map_err(|error| format!("cannot read {at}: {error}"))?;
    Ok(n + m)
}

fn turned(all: &[u32], at: usize) -> Result<u32, Fault> {
    let n = found(all, at).ok_or(Fault::Missing(at))?;
    let m = read(all, at + 1).map_err(|error| format!("[{error}] {{"))?;
    Ok(n * m)
}

fn within(all: &[u32], at: usize) -> Result<(u32, String), String> {
    let pair = (
        read(all, at).map_err(|error| format!("first {error}"))?,
        found(all, at + 1).map(|n| n.to_string()).ok_or_else(|| format!("second after {at}"))?,
    );
    read(all, 0).map_err(|error| format!("unread {error}"))?;
    Ok(pair)
}

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("end {}", self.0);
    }
}

// Ended between the error and the way out.
fn closed(all: &[u32], at: usize) -> Result<u32, String> {
    let mut loud = Loud(1);
    let n = read(all, at).map_err(|error| format!("loud {} {error}", loud.0))?;
    loud = Loud(n);
    let m = found(all, at + 1).ok_or_else(|| format!("after {}", loud.0))?;
    Ok(m)
}

// The error is turned into the function's own before what is open ends.
fn turned_first(all: &[u32], at: usize) -> Result<u32, Fault> {
    let loud = Loud(7);
    let given = Loud(8);
    plain(all, at)?;
    step(at)?;
    let n = plain(all, at + 1)?;
    let left = hand(given);
    step(at + 1)?;
    Ok(n + left + loud.0)
}

fn plain(all: &[u32], at: usize) -> Result<u32, String> {
    all.get(at).copied().ok_or_else(|| format!("none at {at}"))
}

fn step(at: usize) -> Result<(), String> {
    println!("step {at}");
    if at == 1 { Err("stepped".to_owned()) } else { Ok(()) }
}

fn hand(loud: Loud) -> u32 {
    loud.0
}

fn in_a_closure(all: &[u32]) -> Vec<Result<u32, String>> {
    let one = |at: usize| -> Result<u32, String> {
        let n = read(all, at).map_err(|error| format!("inside {error}"))?;
        Ok(n + 1)
    };
    (1..4).map(one).collect()
}

// The error is all there is in the block of its arm.
fn second(line: &str) -> Result<u16, String> {
    let code = line.split_whitespace().nth(1).and_then(|c| c.parse().ok()).ok_or_else(|| {
        format!("bad line {line:?}")
    })?;
    Ok(code)
}

fn main() {
    let all = [4, 5, 6];
    for at in 0..4 {
        println!("{:?}", told(&all, at));
        println!("{:?}", turned(&all, at));
        println!("{:?}", within(&all, at));
        println!("{:?}", closed(&all, at));
        println!("{:?}", turned_first(&all, at));
    }
    for line in ["a 200 ok", "a", "a b"] {
        println!("{:?}", second(line));
    }
    println!("{:?} {:?}", in_a_closure(&all), within(&[], 0));
}
