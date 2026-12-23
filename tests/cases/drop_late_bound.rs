// A value with drop work declared by `let x;` and bound inside a `match` a macro writes, as `syn`'s
// `parenthesized!` does: it ends where Rust ends it, on every way out.
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

struct Noisy(String, Log);
impl Drop for Noisy {
    fn drop(&mut self) {
        self.1.borrow_mut().push(format!("drop {}", self.0));
    }
}

struct Parts {
    token: u32,
    content: Noisy,
}

fn parts(name: &str, log: &Log) -> Result<Parts, u32> {
    if name.is_empty() {
        return Err(7);
    }
    Ok(Parts { token: name.len() as u32, content: Noisy(name.to_string(), log.clone()) })
}

macro_rules! braced {
    ($content:ident = $name:expr, $log:expr) => {
        match parts($name, $log) {
            Ok(p) => {
                $content = p.content;
                _ = $content;
                p.token
            }
            Err(e) => return Err(e),
        }
    };
}

struct Item {
    first: u32,
    token: u32,
    len: u32,
}

fn bound(name: &str, log: &Log) -> Result<u32, u32> {
    let content;
    let token = braced!(content = name, log);
    log.borrow_mut().push(format!("in {}", content.0));
    Ok(token)
}

fn stated(name: &str, log: &Log) -> Result<u32, u32> {
    let content;
    braced!(content = name, log);
    log.borrow_mut().push(format!("stated {}", content.0));
    Ok(0)
}

fn field(name: &str, log: &Log) -> Result<Item, u32> {
    let content;
    Ok(Item {
        first: name.len() as u32 + 1,
        token: braced!(content = name, log),
        len: content.0.len() as u32,
    })
}

fn looped(log: &Log) -> Result<u32, u32> {
    let mut sum = 0;
    for name in ["x", "yy", "zzz"] {
        let content;
        let token = braced!(content = name, log);
        if token == 1 {
            continue;
        }
        sum += content.0.len() as u32;
        if token == 2 {
            break;
        }
    }
    Ok(sum)
}

fn main() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let a = bound("ab", &log);
    log.borrow_mut().push(format!("{a:?}"));
    let b = bound("", &log);
    log.borrow_mut().push(format!("{b:?}"));
    let c = stated("cd", &log);
    log.borrow_mut().push(format!("{c:?}"));
    let d = field("efg", &log).map(|i| i.first * 100 + i.token * 10 + i.len);
    log.borrow_mut().push(format!("{d:?}"));
    let e = looped(&log);
    log.borrow_mut().push(format!("{e:?}"));
    for line in log.borrow().iter() {
        println!("{line}");
    }
}
