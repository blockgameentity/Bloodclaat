//! An error bound whole beside its pattern, and given back once something else is done.
#[derive(Debug)]
struct Run {
    id: String,
    n: u32,
}

#[derive(Debug)]
enum Failed {
    Conflict(String),
    Other(u32),
}

struct Log(Vec<String>);

impl Drop for Log {
    fn drop(&mut self) {
        println!("closed {}", self.0.len());
    }
}

fn enqueue(log: &mut Log, n: u32) -> Result<Run, Failed> {
    log.0.push(n.to_string());
    match n {
        0 => Err(Failed::Conflict("running".into())),
        1 => Err(Failed::Other(n)),
        _ => Ok(Run { id: format!("r{n}"), n: n * 2 }),
    }
}

fn commit(log: Log, ok: bool) -> Result<usize, Failed> {
    if ok { Ok(log.0.len()) } else { Err(Failed::Other(9)) }
}

fn run(n: u32, ok: bool) -> Result<Option<Run>, Failed> {
    let mut log = Log(vec!["begun".into()]);
    let run = match enqueue(&mut log, n) {
        Ok(run) => run,
        Err(refusal @ Failed::Conflict(_)) => {
            commit(log, ok)?;
            return Err(refusal);
        }
        Err(other) => return Err(other),
    };
    let told = format!("{} {}", run.id, run.n);
    println!("{} {told}", commit(log, ok)?);
    Ok(Some(run))
}

fn main() {
    for n in 0..3 {
        println!("{:?} {:?}", run(n, true), run(n, false));
    }
}
