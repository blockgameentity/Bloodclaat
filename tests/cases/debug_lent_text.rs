// `{:?}` of what holds a `&String`: an `Option`, a `Result`, a `Bound`, a tuple, a list, a map's entry.
use std::collections::{BTreeMap, HashMap};
use std::ops::Bound;

pub struct Entry {
    name: String,
}

#[derive(Debug)]
pub struct Shown<'a> {
    of: Option<&'a String>,
    all: Vec<&'a String>,
}

fn found<'a>(list: &'a [String], name: &str) -> Option<&'a String> { list.iter().find(|x| *x == name) }

fn checked<'a>(list: &'a [String], name: &str) -> Result<&'a String, String> {
    found(list, name).ok_or_else(|| format!("no {name}"))
}

fn bound(list: &[String], open: bool) -> Bound<&String> {
    if open { Bound::Excluded(&list[0]) } else { Bound::Included(&list[1]) }
}

pub fn run() -> String {
    let list = vec!["a\"b".to_string(), "c".to_string()];
    let entries = [Entry { name: "n".to_string() }];
    let mut map: HashMap<u8, String> = HashMap::new();
    map.insert(1, "one".to_string());
    let mut tree: BTreeMap<String, String> = BTreeMap::new();
    tree.insert("k".to_string(), "v\n".to_string());
    let pair: (&String, u8) = (&list[0], 2);
    let refs: Vec<&String> = list.iter().collect();
    let shown = Shown { of: found(&list, "c"), all: refs.clone() };
    let mut out = format!(
        "{:?} {:?} {:?} {:?} {:?}\n",
        found(&list, "c"), found(&list, "d"), entries.first().map(|x| &x.name), checked(&list, "a\"b"), checked(&list, "x")
    );
    out += &format!("{:?} {:?} {:?} {:?} {:?}\n", bound(&list, true), bound(&list, false), pair, Some(pair), refs);
    out += &format!("{:?} {:?} {:?}\n", map.get(&1), map.get(&2), tree.get("k"));
    out += &format!("{:#?} {:#?} {:#?}\n{:>9?}|{:<9?}|", found(&list, "c"), Some(pair), shown, Some(&list[1]), Some(&list[1]));
    out
}
