// `?`, `ok`, `map_err` and `ok_or` behind a call of a function held in a value that is lent something, at once and by a name first.
#[derive(Debug, Default)]
struct Seen {
    all: Vec<i64>,
}

fn add(seen: &mut Seen, n: i64) -> Result<usize, String> {
    seen.all.push(n);
    if n > 3 { Err(format!("{n} is too large")) } else { Ok(seen.all.len()) }
}

fn skip(seen: &mut Seen, n: i64) -> Result<usize, String> {
    if n == 0 { Err("nothing".into()) } else { Ok(seen.all.len()) }
}

fn last(seen: &Seen, n: usize) -> Option<i64> {
    seen.all.get(n).copied()
}

type Step = fn(&mut Seen, i64) -> Result<usize, String>;

struct Plan {
    step: Step,
}

fn run(seen: &mut Seen, step: Step, n: i64) -> Result<usize, String> {
    let first = step(seen, n)?;
    let held = step(seen, n + 1);
    let second = held?;
    Ok(first * 10 + second)
}

fn planned(seen: &mut Seen, plan: &Plan, n: i64) -> Result<usize, String> {
    let got = (plan.step)(seen, n)?;
    let other = (plan.step)(seen, n).map_err(|e| format!("again: {e}"))?;
    Ok(got + other)
}

fn found(seen: &Seen, ask: fn(&Seen, usize) -> Option<i64>, n: usize) -> Option<i64> {
    let v = ask(seen, n)?;
    Some(v + 1)
}

fn told(seen: &Seen, ask: fn(&Seen, usize) -> Option<i64>, n: usize) -> Result<i64, String> {
    let v = ask(seen, n).ok_or("none there")?;
    let w = ask(seen, n + 1).ok_or_else(|| format!("none at {}", n + 1))?;
    Ok(v + w)
}

fn main() {
    let mut seen = Seen::default();
    for n in [1, 2, 3, 0, 9] {
        println!("{:?} {:?}", run(&mut seen, add, n), seen);
        println!("{:?}", run(&mut seen, skip, n));
        let step: Step = if n % 2 == 0 { skip } else { add };
        println!("{:?}", step(&mut seen, n).ok());
        println!("{:?}", planned(&mut seen, &Plan { step: add }, n));
    }
    for n in [0, 2, 40] {
        println!("{:?} {:?}", found(&seen, last, n), told(&seen, last, n));
    }
}
