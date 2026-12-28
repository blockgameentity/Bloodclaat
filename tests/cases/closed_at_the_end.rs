// What a function opens, uses and closes, with a word printed for each end: at every way out, after the answer is worked out and in
// reverse. And what must go on being closed where it is: one given on, written anew, taken, or behind one that is.
use std::cell::RefCell;

thread_local! {
    static SAID: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn say(s: String) {
    SAID.with(|all| all.borrow_mut().push(s));
}

struct Loud {
    name: String,
    n: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        say(format!("end {} {}", self.name, self.n));
    }
}

fn loud(name: &str, n: u32) -> Loud {
    say(format!("open {name}"));
    Loud { name: name.to_owned(), n }
}

fn asked(n: u32, bad: u32) -> Result<u32, String> {
    say(format!("asked {n}"));
    if n == bad { Err(format!("bad {n}")) } else { Ok(n * 2) }
}

// The answer is worked out first, also where it leaves early.
fn answered(bad: u32) -> Result<u32, String> {
    let a = loud("a", 1);
    let first = asked(a.n, bad)?;
    let b = loud("b", first);
    let second = asked(b.n, bad)?;
    if second == 4 && bad == 9 {
        return asked(a.n + b.n, bad);
    }
    asked(second + a.n, bad)
}

// Text copied out of what is closed.
fn copied(bad: u32) -> Result<String, String> {
    let a = loud("copied", 1);
    asked(1, bad)?;
    let name = a.name.as_str();
    if bad == 7 {
        return Ok(name.to_owned());
    }
    asked(2, bad)?;
    Ok(format!("{name}!"))
}

// One in a block of its own, and lists and texts between them, which nothing is printed for.
fn nested(bad: u32) -> Result<usize, String> {
    let a = loud("outer", 1);
    let list = vec![a.name.clone(), "x".to_owned()];
    let size = {
        let b = loud("inner", 2);
        let text = format!("{}{}", list[0], b.name);
        let got = asked(b.n, bad)?;
        say(format!("in {got}"));
        text.len()
    };
    let c = loud("last", 3);
    asked(c.n, bad)?;
    Ok(size + list.len())
}

fn looped(stop: u32, skip: u32) -> Result<u32, String> {
    let all = loud("all", 0);
    let mut sum = 0;
    for n in 1..5 {
        let a = loud("turn", n);
        if n == skip {
            continue;
        }
        if n == stop {
            break;
        }
        sum += asked(a.n, 4)?;
    }
    let found = loop {
        let b = loud("once", sum);
        if b.n > 100 {
            continue;
        }
        break b.n + 1;
    };
    Ok(found + all.n)
}

// The second hides the first, which still ends, after it.
fn hidden(bad: u32) -> Result<u32, String> {
    let a = loud("old", 1);
    let a = loud("new", a.n + 1);
    asked(a.n, bad)?;
    Ok(a.n)
}

// Written to, but the same value to the end.
fn changed(bad: u32) -> Result<u32, String> {
    let mut a = loud("changed", 1);
    a.n += 5;
    asked(a.n, bad)?;
    a.name.push('!');
    Ok(a.n)
}

fn takes(l: Loud) -> u32 {
    say(format!("taken {}", l.name));
    l.n
}

// In a block that `?` takes apart where it stands, and in one that is given to a call.
fn operand(bad: u32) -> Result<u32, String> {
    let n = ({
        let a = loud("operand", 1);
        asked(a.n, bad)?;
        asked(2, bad)
    })? + 1;
    let c = loud("named", {
        let b = loud("given to", n);
        asked(3, bad)?;
        asked(b.n, bad)?
    });
    Ok(n + c.n)
}

// Given on, on one path or on all.
fn given(bad: u32) -> Result<u32, String> {
    let a = loud("given", 1);
    let b = loud("behind", 2);
    asked(1, bad)?;
    let n = if bad == 5 { takes(a) } else { 0 };
    asked(2, bad)?;
    Ok(n + takes(b))
}

// Written anew: the first ends there.
fn anew(bad: u32) -> Result<u32, String> {
    let mut a = loud("first", 1);
    let b = loud("beside", 2);
    asked(a.n, bad)?;
    a = loud("second", b.n + 1);
    asked(a.n, bad)?;
    Ok(a.n)
}

// Another stands in its place at the end.
fn replaced(bad: u32) -> Result<u32, String> {
    let mut a = loud("before", 1);
    let b = loud("beside", 2);
    asked(b.n, bad)?;
    let old = std::mem::replace(&mut a, loud("after", 4));
    asked(old.n, bad)?;
    Ok(a.n)
}

// An owned parameter is there before all of them.
fn owned(p: Loud, bad: u32) -> Result<u32, String> {
    let a = loud("mine", 1);
    asked(p.n, bad)?;
    Ok(a.n)
}

fn within(bad: u32) -> Vec<Result<u32, String>> {
    [1, 2].iter().map(|n| {
        let a = loud("closure", *n);
        let got = asked(a.n, bad)?;
        Ok(got + a.n)
    }).collect()
}

struct Holder {
    kept: Loud,
    size: u32,
}

impl Drop for Holder {
    fn drop(&mut self) {
        say(format!("end holder of {}", self.kept.name));
    }
}

fn holder(kept: Loud) -> Holder {
    let size = kept.n + 10;
    Holder { kept, size }
}

// Given on in one arm of three, and closed at every other way out.
fn one_of_three(which: u32, bad: u32) -> Result<u32, String> {
    let a = loud("three", 1);
    asked(a.n, bad)?;
    let got = match which % 3 {
        0 => a.n,
        1 => takes(a),
        _ => {
            if bad == 6 {
                return Err(format!("six {}", a.name));
            }
            asked(a.n + 1, bad)?
        }
    };
    asked(got, bad)?;
    Ok(got + 1)
}

// Given on by all, and then an error: closed by hand up to there, as a `defer` would ask for a copy of it.
fn straight(bad: u32) -> Result<u32, String> {
    let a = loud("straight", 1);
    asked(1, bad)?;
    asked(2, bad)?;
    if bad == 5 {
        return Err(a.name.clone());
    }
    let n = takes(a);
    asked(n + 2, bad)?;
    Ok(n)
}

// The second takes the first, and is given on in one arm. No way out closes both.
fn second_takes_first(which: u32, bad: u32) -> Result<u32, String> {
    let s = loud("socket", 1);
    asked(1, bad)?;
    asked(s.n + 1, bad)?;
    if bad == 7 {
        return Err("seven".to_owned());
    }
    let r = holder(s);
    asked(3, bad)?;
    let n = match which {
        1 if r.size > 100 => return Err("big".to_owned()),
        1 => asked(r.size, 11)?,
        _ => {
            let whole = r;
            say(format!("whole {}", whole.kept.name));
            whole.size
        }
    };
    asked(5, bad)?;
    Ok(n)
}

// Its own in each turn, given on in some.
fn each_turn(bad: u32) -> Result<u32, String> {
    let mut sum = 0;
    for n in 1..5 {
        let a = loud("each", n);
        if n == 2 {
            continue;
        }
        asked(a.n, bad)?;
        if n == 3 {
            sum += takes(a);
        } else if bad == 9 {
            break;
        }
        asked(n + 4, bad)?;
        sum += 1;
    }
    Ok(sum)
}

// Made outside of the loop that gives it on, and ended by name on one way.
fn outside(bad: u32) -> Result<u32, String> {
    let a = loud("outside", 1);
    let b = loud("by name", 2);
    asked(1, bad)?;
    if bad == 2 {
        drop(b);
        say("ended".to_owned());
        return Err("two".to_owned());
    }
    asked(b.n + 1, bad)?;
    for n in 0..3 {
        if n + 5 == bad {
            return Ok(takes(a) + b.n);
        }
    }
    asked(4, bad)?;
    Ok(a.n)
}

// What is given beside it may leave first.
fn beside(bad: u32) -> Result<u32, String> {
    let a = loud("near", 1);
    asked(1, bad)?;
    asked(2, bad)?;
    let n = both(asked(3, bad)?, a);
    asked(n, bad)?;
    Ok(n)
}

fn both(n: u32, l: Loud) -> u32 {
    takes(l) + n
}

pub fn run() -> String {
    let mut out = Vec::new();
    for bad in [0, 1, 2, 3, 5, 6, 7, 9] {
        out.push(format!("{:?} {:?} {:?}", answered(bad), copied(bad), nested(bad)));
        out.push(format!("{:?}", operand(bad)));
        out.push(format!("{:?} {:?} {:?}", hidden(bad), changed(bad), given(bad)));
        out.push(format!("{:?} {:?} {:?} {:?}", anew(bad), replaced(bad), owned(loud("param", 3), bad), within(bad)));
    }
    for bad in 0..12 {
        out.push(format!("{:?} {:?} {:?}", straight(bad), each_turn(bad), outside(bad)));
        out.push(format!("{:?} {:?} {:?}", second_takes_first(0, bad), second_takes_first(1, bad), beside(bad)));
        out.push(format!("{:?} {:?} {:?}", one_of_three(0, bad), one_of_three(1, bad), one_of_three(2, bad)));
    }
    for (stop, skip) in [(9, 9), (3, 1), (1, 2), (4, 2)] {
        out.push(format!("{:?}", looped(stop, skip)));
    }
    let said = SAID.with(|s| s.borrow().join("\n"));
    format!("{}\n{said}", out.join("\n"))
}
