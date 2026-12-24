//! A value with drop work given to a function that is only known as it runs.

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

enum Command {
    Copy(Noisy),
    Stop,
}

fn record(n: u32, command: Command) {
    match command {
        Command::Copy(x) => println!("record {n} {}", x.0),
        Command::Stop => println!("record {n} stop"),
    }
}

fn swallow(n: u32, _command: Command) {
    println!("swallow {n}");
}

fn draw(push: fn(u32, Command), stop: bool) -> Result<u32, u32> {
    push(1, Command::Copy(Noisy(1)));
    let kept = Noisy(2);
    if stop {
        push(2, Command::Copy(kept));
        return Err(2);
    }
    push(3, Command::Stop);
    println!("end {}", kept.0);
    Ok(3)
}

fn once(make: impl FnOnce(Noisy, u32) -> u32) -> u32 {
    let got = make(Noisy(4), 1);
    println!("made {got}");
    got
}

fn many(f: &dyn Fn(Noisy) -> u32) -> u32 {
    f(Noisy(5)) + f(Noisy(6))
}

fn generic<F: FnMut(Noisy)>(mut f: F) {
    f(Noisy(7));
    f(Noisy(8));
}

fn give(f: impl Fn(Noisy)) {
    f(Noisy(9));
    println!("given");
}

struct Stored {
    each: Box<dyn Fn(Noisy)>,
}

fn stored() {
    let kept = Stored {
        each: Box::new(|_| println!("stored")),
    };
    (kept.each)(Noisy(30));
    println!("after stored");
    (kept.each)(Noisy(31));
}

pub fn run() -> String {
    stored();
    give(drop);
    let a = draw(record, false);
    let b = draw(swallow, true);
    let c = once(|n, more| n.0 + more);
    let d = once(|_, more| more);
    let e = many(&|n| n.0);
    let mut held = Vec::new();
    generic(|n| held.push(n));
    println!("held {}", held.len());
    format!("{a:?} {b:?} {c} {d} {e}")
}
