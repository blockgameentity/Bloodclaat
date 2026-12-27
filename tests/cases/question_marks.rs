// `?` is Blood's own where the error is handed on as it is, behind a `map_err` where `From` makes
// another of it, and a `match` still where something ends before the function is left.
use std::cell::RefCell;
use std::fmt;
use std::num::ParseIntError;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
enum Fault {
    Bad(String),
    Worse { at: usize },
}

#[derive(Debug)]
enum Outer {
    Of(Fault),
    Number(ParseIntError),
}

impl From<Fault> for Outer {
    fn from(f: Fault) -> Self {
        Outer::Of(f)
    }
}

impl From<ParseIntError> for Outer {
    fn from(e: ParseIntError) -> Self {
        Outer::Number(e)
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Bad(s) => write!(f, "bad {s}"),
            Fault::Worse { at } => write!(f, "worse at {at}"),
        }
    }
}

impl std::error::Error for Fault {}

struct Noisy(&'static str, Rc<RefCell<Vec<String>>>);

impl Drop for Noisy {
    fn drop(&mut self) {
        self.1.borrow_mut().push(format!("end {}", self.0));
    }
}

fn item(n: usize) -> Result<Vec<usize>, Fault> {
    if n == 0 { Err(Fault::Bad("zero".to_string())) } else { Ok(vec![n; n]) }
}

fn unit(n: usize) -> Result<(), Fault> {
    if n > 3 { Err(Fault::Worse { at: n }) } else { Ok(()) }
}

fn part(xs: &[usize], n: usize) -> Result<&[usize], Fault> {
    if n > xs.len() { Err(Fault::Worse { at: n }) } else { Ok(&xs[..n]) }
}

fn word(s: &str, n: usize) -> Option<&str> {
    s.split(' ').nth(n)
}

fn plain(n: usize) -> Result<usize, Fault> {
    let it = item(n)?;
    unit(n)?;
    let made = item(it.len() - 1);
    let next = made?;
    Ok(next[0] + it[0])
}

fn both(n: usize) -> Result<usize, Fault> {
    Ok(item(n)?.len() * 10 + item(n - 1)?.len())
}

fn views(xs: &[usize], n: usize) -> Result<&[usize], Fault> {
    let head = part(xs, n)?;
    Ok(&head[1..])
}

fn letters(s: &str, n: usize) -> Option<usize> {
    let w = word(s, n)?;
    let first = w.chars().next()?;
    Some(w.len() + first as usize)
}

fn converted(s: &str) -> Result<usize, Outer> {
    let n: usize = s.parse()?;
    unit(n)?;
    Ok(item(n)?.len())
}

fn boxed(s: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let n: usize = s.parse()?;
    unit(n)?;
    Ok(item(n)?.len())
}

fn summed(xs: &[usize]) -> Result<usize, Fault> {
    let mut sum = 0;
    for x in xs {
        sum += match x {
            1 => 100,
            _ => item(*x)?.len(),
        };
        if sum > 200 {
            unit(sum)?;
        }
    }
    Ok(sum)
}

fn in_closures(xs: &[usize]) -> Result<Vec<usize>, Fault> {
    let all: Result<Vec<usize>, Fault> = xs.iter().map(|x| Ok(item(*x)?.len() + 1)).collect();
    let all = all?;
    Ok(all)
}

fn ending(n: usize, log: &Rc<RefCell<Vec<String>>>) -> Result<usize, Fault> {
    let _a = Noisy("a", log.clone());
    let it = item(n)?;
    let _b = Noisy("b", log.clone());
    unit(n)?;
    log.borrow_mut().push("through".to_string());
    Ok(it.len())
}

struct Counter {
    seen: usize,
}

impl Counter {
    fn next(&mut self, n: usize) -> Result<usize, Fault> {
        self.seen += 1;
        unit(n)?;
        self.seen += 10;
        Ok(self.seen)
    }

    fn twice(&mut self, n: usize) -> Result<usize, Fault> {
        Ok(self.next(1)? + self.next(n)?)
    }
}

fn main() {
    for n in 0..5 {
        println!("{:?} {:?}", plain(n), both(n + 1).map(|x| x + 1));
    }
    let xs = [4, 5, 6];
    println!("{:?} {:?}", views(&xs, 2), views(&xs, 9));
    println!("{:?} {:?} {:?}", letters("ab cde", 1), letters("ab cde", 2), letters("ab ", 1));
    for s in ["2", "x", "0", "7", ""] {
        println!("{:?}", converted(s));
        match boxed(s) {
            Ok(n) => println!("{n}"),
            Err(e) => println!("{e}"),
        }
    }
    println!("{:?} {:?} {:?}", summed(&[1, 2]), summed(&[2, 0, 1]), summed(&[1, 1, 1, 0]));
    println!("{:?} {:?}", in_closures(&[1, 2]), in_closures(&[1, 0]));
    let log = Rc::new(RefCell::new(Vec::new()));
    println!("{:?} {:?} {:?}", ending(0, &log), ending(4, &log), ending(2, &log));
    println!("{:?}", log.borrow());
    let mut c = Counter { seen: 0 };
    println!("{:?} {:?} {}", c.twice(2), c.twice(9), c.seen);
}
