// What a maintainer would not have named has no name: a value made for the one statement behind it, a list gathered for a local, an
// option whose absence is told. And those that must stay apart: a name that is read on, what runs between, and a drop.
//@ file-has: main.blood let .Some(mac) = 
//@ file-has: main.blood let .Some(_) = 
//@ file-lacks: main.blood context_of
use anyhow::{Context, Result};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

struct Node {
    mac: Option<String>,
    port: Option<u16>,
}

thread_local! {
    static SAID: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn say(s: &str) -> usize {
    SAID.with(|all| {
        all.borrow_mut().push(s.to_owned());
        all.borrow().len()
    })
}

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("end of {}", self.0);
    }
}

fn wake(name: &str, node: &Node) -> Result<String> {
    let mac = node.mac.clone().with_context(|| format!("{name} has no address ({})", say("asked")))?;
    Ok(format!("{name}={mac}"))
}

/// The message reads the outer local of the name that is declared.
fn hides(port: &Node) -> Result<u16> {
    let port = port.port.with_context(|| format!("no port beside {:?}", port.mac))?;
    Ok(port + 1)
}

fn check(all: &BTreeMap<String, Node>, name: &str) -> Result<()> {
    all.get(name).with_context(|| format!("{name:?} is not known"))?;
    Ok(())
}

fn find<'a>(all: &'a BTreeMap<String, Node>, name: &str) -> Result<&'a Node> {
    all.get(name).with_context(|| {
        let known: Vec<&str> = all.keys().map(String::as_str).collect();
        format!("no {name} (known: {})", known.join(", "))
    })
}

fn both(a: Option<u32>, b: Option<u32>) -> Result<u32> {
    // The second is asked for only where the first is there.
    let sum = a.with_context(|| format!("no first {}", say("first")))? + b.with_context(|| format!("no second {}", say("second")))?;
    Ok(sum)
}

fn parsed(s: &str) -> Result<i32> {
    let n = s.parse::<i32>().with_context(|| {
        let at = say(s);
        format!("parsing {s} at {at}")
    })?;
    Ok(n * 2)
}

fn twice(first: Option<u32>, second: Option<u32>) -> Result<String> {
    let _end = Loud("twice");
    let n = first.with_context(|| format!("first {}", say("n")))?;
    let n = second.map(|m| m + n).with_context(|| format!("second after {n}"))?;
    let n = format!("{n} {}", n + 1);
    Ok(n)
}

fn home(given: Option<&str>) -> Option<PathBuf> {
    given.map(PathBuf::from)
}

fn state_dir() -> PathBuf {
    std::env::var_os("NAMES_JOINED_IS_NOT_SET").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/var/lib"))
}

fn listed(all: &BTreeMap<String, Node>) -> Vec<String> {
    let mut found: Vec<String> = all.iter().filter(|(_, n)| n.mac.is_some()).map(|(k, _)| k.to_uppercase()).collect();
    let named = all.values().filter_map(|n| n.mac.as_deref()).map(|m| m.len()).sum::<usize>();
    found.push(named.to_string());
    for port in [9u16, 7] {
        found.push(format!("{port}"));
    }
    let made: Vec<String> = found.iter().map(|f| format!("<{f}>")).collect();
    let out = found.len();
    let items: Vec<usize> = made.iter().map(String::len).collect();
    println!("{out} {items:?} {found:?}");
    made
}

/// What is walked is kept: the items are given away, from a list written there and from one a call answers.
fn walked() -> Vec<Vec<u8>> {
    let mut kept = Vec::new();
    for data in [vec![1u8, 2], vec![]] {
        kept.push(data);
    }
    for data in lists(2) {
        kept.push(data);
    }
    kept
}

/// Lists that are only read, whose items have their type by the name of the list.
fn read(name: &str) -> usize {
    let own = name.to_owned();
    let mut sum = 0;
    for n in [9usize, 7] {
        sum += n;
    }
    for s in [own.clone(), "b".to_owned()] {
        sum += s.len();
    }
    for s in ["c", "dd"] {
        sum += s.len();
    }
    sum
}

fn lists(n: u8) -> Vec<Vec<u8>> {
    (0..n).map(|i| vec![i; 2]).collect()
}

fn shown(r: Result<impl std::fmt::Debug>) {
    match r {
        Ok(v) => println!("ok {v:?}"),
        Err(e) => println!("error {e:#}"),
    }
}

fn main() {
    let mut all = BTreeMap::new();
    all.insert("desk".to_owned(), Node { mac: Some("aa:bb".to_owned()), port: Some(80) });
    all.insert("shelf".to_owned(), Node { mac: None, port: None });
    for name in ["desk", "shelf", "attic"] {
        shown(check(&all, name));
        match find(&all, name) {
            Ok(node) => {
                shown(wake(name, node));
                shown(hides(node));
            }
            Err(e) => println!("error {e:#}"),
        }
    }
    shown(both(Some(1), Some(2)));
    shown(both(Some(1), None));
    shown(both(None, None));
    shown(parsed("21"));
    shown(parsed("x1"));
    shown(twice(Some(1), Some(2)));
    shown(twice(Some(1), None));
    shown(twice(None, None));
    println!("{:?} {:?}", home(Some("/a/b")), home(None));
    println!("{}", state_dir().display());
    println!("{:?}", listed(&all));
    println!("{:?}", walked());
    println!("{}", read("abc"));
    SAID.with(|s| println!("{:?}", s.borrow()));
}
