// Chains that are stepped where no list and position says where they are: each is an object.
use std::collections::{BTreeMap, BTreeSet};

struct Cmd {
    names: Vec<String>,
}

impl Cmd {
    fn all(&self) -> impl Iterator<Item = &String> {
        self.names.iter()
    }
}

fn main() {
    let val = String::from("a=b=c");
    let mut iter = val.split('=');
    println!("{} {:?}", iter.next().unwrap().to_owned(), iter.next().map(|s| s.to_owned()));
    while let Some(part) = iter.next() {
        println!("{part}");
    }
    let cmd = Cmd { names: vec!["alpha".into(), "beta".into(), "apex".into()] };
    let arg = "a";
    let mut found = cmd.all().filter_map(|s| if s.starts_with(arg) { Some(s.as_str()) } else { None });
    println!("{:?} {:?}", found.next(), found.next());
    let m: BTreeMap<u32, u32> = [(1, 2), (3, 4), (5, 6)].into_iter().collect();
    let mut candidates = m.range(..4).filter(|(k, _)| **k > 0);
    if let Some((k, v)) = candidates.next() {
        println!("{k} {v}");
    }
    println!("{:?}", candidates.next());
    let a: BTreeSet<u32> = [1, 2, 3].into_iter().collect();
    let b: BTreeSet<u32> = [4, 5].into_iter().collect();
    let (mut ita, mut itb) = (a.iter().cloned(), b.iter().cloned());
    let (x, y) = (ita.next().unwrap(), itb.next().unwrap());
    println!("{x} {y} {:?} {:?}", ita.next(), itb.next_back());
}
