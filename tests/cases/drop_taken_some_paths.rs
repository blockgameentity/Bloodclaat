// A whole local that one arm, or one branch, takes by its pattern, and that lives on elsewhere.
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

struct Noisy(String, Log);

impl Drop for Noisy {
    fn drop(&mut self) {
        self.1.borrow_mut().push(format!("drop {}", self.0));
    }
}

enum Shape {
    One(Noisy),
    Other(Noisy),
    Empty,
}

fn make(n: u32, log: &Log) -> Shape {
    match n % 3 {
        0 => Shape::One(Noisy(format!("one {n}"), log.clone())),
        1 => Shape::Other(Noisy(format!("other {n}"), log.clone())),
        _ => Shape::Empty,
    }
}

fn say(log: &Log, what: String) {
    log.borrow_mut().push(what);
}

fn one_arm(n: u32, log: &Log) {
    let s = make(n, log);
    match s {
        Shape::One(x) => say(log, format!("took {}", x.0)),
        _ => say(log, "left".to_string()),
    }
    say(log, "after".to_string());
}

fn guarded(n: u32, keep: bool, log: &Log) {
    let s = if n == 0 {
        None
    } else {
        Some(Noisy(format!("guarded {n}"), log.clone()))
    };
    match s {
        Some(x) if !keep => say(log, format!("took {}", x.0)),
        Some(y) if n == 2 => say(log, format!("took {}", y.0)),
        _ => say(log, "left".to_string()),
    }
    say(log, "after".to_string());
}

fn on_one_branch(n: u32, go: bool, log: &Log) {
    let s = Some(Noisy(format!("opt {n}"), log.clone()));
    if go {
        if let Some(x) = s {
            say(log, format!("took {}", x.0));
        }
        say(log, "inside".to_string());
    }
    say(log, "after".to_string());
}

fn leaving(n: u32, log: &Log) -> Result<(), u32> {
    let s = make(n, log);
    match s {
        Shape::One(x) => {
            say(log, format!("took {}", x.0));
            return Err(n);
        }
        Shape::Empty => say(log, "empty".to_string()),
        _ => {
            check(n, log)?;
        }
    }
    say(log, "after".to_string());
    Ok(())
}

fn check(n: u32, log: &Log) -> Result<(), u32> {
    say(log, format!("check {n}"));
    if n > 3 {
        Err(n)
    } else {
        Ok(())
    }
}

fn looped(log: &Log) {
    for n in 0..7 {
        let s = make(n, log);
        match s {
            Shape::One(x) => {
                if x.0.ends_with('3') {
                    continue;
                }
                say(log, format!("took {}", x.0));
            }
            Shape::Other(_) if n > 3 => break,
            _ => say(log, "left".to_string()),
        }
        say(log, format!("turn {n}"));
    }
}

fn main() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    for n in 0..3 {
        one_arm(n, &log);
        guarded(n, true, &log);
        guarded(n, false, &log);
    }
    on_one_branch(1, true, &log);
    on_one_branch(2, false, &log);
    for n in [0, 1, 2, 3, 4] {
        let r = leaving(n, &log);
        say(&log, format!("{r:?}"));
    }
    looped(&log);
    for line in log.borrow().iter() {
        println!("{line}");
    }
}
