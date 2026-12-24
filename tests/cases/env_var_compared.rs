//! What `env::var` answers compared, and a directory walked.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Reg(u32);

fn wanted() -> u32 {
    let a = std::env::var("BLOODCLAAT_UNSET") == Ok("1".to_string());
    let b = std::env::var("BLOODCLAAT_UNSET") != Ok("0".into());
    a as u32 * 10 + b as u32
}

fn entries(skip: &str) -> usize {
    let mut n = 0;
    let Ok(found) = std::fs::read_dir(".") else {
        return 99;
    };
    for e in found.flatten() {
        let name = e.file_name();
        if name == skip {
            continue;
        }
        n += e.path().is_dir() as usize;
    }
    n = (n > 0) as usize;
    let listed = std::fs::read_dir(".").map(|d| d.flatten().filter(|e| e.path().is_dir()).count() > 0);
    n + listed.map_or(0, |x| x as usize)
}

fn keys() -> u32 {
    let mut t: HashMap<(u8, u8, Option<Reg>), u32> = HashMap::new();
    t.insert((1, 2, Some(Reg(1))), 4);
    let mut s: Vec<HashSet<(Option<Reg>, bool)>> = vec![HashSet::new()];
    s[0].insert((None, true));
    let again = s[0].insert((None, true));
    t[&(1, 2, Some(Reg(1)))] + again as u32
}

pub fn run() -> String {
    format!("{} {} {}", wanted(), entries("x"), keys())
}
