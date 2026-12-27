// The first and last entry, key and value of a map and member of a set, asked for in every everyday way.
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub struct Shop {
    stock: BTreeMap<String, Vec<u8>>,
}

impl Shop {
    fn first(&self) -> Option<(&String, &Vec<u8>)> { self.stock.iter().next() }
    fn name(&self) -> Option<&str> { self.stock.first_key_value().map(|(k, _)| k.as_str()) }
    fn low(&self, any: bool) -> Option<&String> { if !any { return None; } self.stock.keys().next() }
    fn last_len(&self) -> Option<usize> { let (_, v) = self.stock.last_key_value()?; Some(v.len()) }
    fn last_or_leave(&self) -> usize { let (k, v) = match self.stock.last_key_value() { Some(e) => e, None => return 0 }; k.len() + v.len() }
    fn first_or_panic(&self) -> usize { let (k, v) = match self.stock.first_key_value() { Some(e) => e, None => panic!("empty") }; k.len() + v.len() }
}

fn tree() -> BTreeMap<String, String> { [("b", "2"), ("a", "1\n"), ("c", "3")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }

fn iflet() -> String {
    let mut out = String::new();
    let t = tree();
    if let Some((k, v)) = t.iter().next() { out += &format!("{k}{v}"); } if let Some((k, v)) = t.first_key_value() { out += k;
    out += v; }
    out
}

fn back() -> String {
    let mut out = String::new();
    let t = tree();
    if let Some((k, v)) = t.iter().next_back() { out += &format!("{k}{v}"); } if let Some((k, v)) = t.last_key_value() { out += k;
    out += v; }
    out
}

fn kept() -> String {
    let mut out = String::new();
    let t = tree();
    let kept = t.iter().next();
    if let Some((k, _)) = kept { out += k; } let l = t.last_key_value();
    if let Some((_, v)) = &l { out += v; } out += &format!("{:?} {:?}", kept, l);
    out
}

fn debug() -> String {
    let mut out = String::new();
    let mut t = tree();
    out += &format!("{:?} {:?} {:?} {:?}", t.iter().next(), t.iter().next_back(), t.first_key_value(), t.last_key_value());
    t.clear();
    out += &format!("{:?} {:?}", t.iter().next(), t.last_key_value());
    out
}

fn unwrap() -> String {
    let mut out = String::new();
    let t = tree();
    let (k, v) = t.first_key_value().unwrap();
    out += k;
    out += v;
    let k2 = t.iter().next().unwrap().0;
    out += k2;
    out += t.iter().next_back().unwrap().1;
    out += &t.last_key_value().map(|(k, v)| format!("{k}={v}")).unwrap_or_default();
    out += &format!("{} {}", t.first_key_value().is_some(), t.iter().next().is_none());
    out
}

fn answered() -> String {
    let mut out = String::new();
    let s = Shop { stock: [("x".to_string(), vec![1u8, 2])].into_iter().collect() };
    if let Some((k, v)) = s.first() { out += &format!("{k} {v:?}"); } out += &format!("{:?} {:?} ", s.low(true), s.low(false));
    out += s.name().unwrap_or("none");
    out += &format!("{:?}", s.last_len());
    out += &format!("{} {} {}", s.last_or_leave(), s.first_or_panic(), Shop { stock: BTreeMap::new() }.last_or_leave());
    out
}

fn hash() -> String {
    let mut out = String::new();
    let mut m: HashMap<String, String> = HashMap::new();
    m.insert("k".to_string(), "v".to_string());
    if let Some((k, v)) = m.iter().next() { out += &format!("{k}{v}"); } let kept = m.iter().next();
    out += &format!("{:?} {:?} {:?}", kept, m.keys().next(), m.values().next());
    out
}

fn set() -> String {
    let mut out = String::new();
    let s: BTreeSet<String> = ["b", "a", "c"].iter().map(|x| x.to_string()).collect();
    if let Some(x) = s.iter().next() { out += x; } if let Some(x) = s.first() { out += x; } let l = s.last();
    out += &format!("{:?} {:?} {:?}", l, s.iter().next_back(), s.first());
    out
}

fn keys() -> String {
    let mut out = String::new();
    let t = tree();
    if let Some(k) = t.keys().next() { out += k; } let v = t.values().next_back();
    out += &format!("{:?} {:?} {:?}", v, t.keys().next_back(), t.values().next());
    out
}

fn num() -> String {
    let mut out = String::new();
    let t: BTreeMap<u32, (u8, char)> = [(3, (1, (b"x"[0]) as char)), (1, (2, (b"y"[0]) as char))].into_iter().collect();
    let kept = t.iter().next();
    out += &format!("{:?} {:?} {:?}", kept, t.last_key_value(), t.iter().next_back().map(|(k, v)| *k + v.0 as u32));
    out
}

fn arrays() -> String {
    let mut t: BTreeMap<[u8; 2], String> = BTreeMap::new();
    t.insert([2, 1], "later".to_string());
    t.insert([1, 9], "first".to_string());
    let first = t.iter().next().map(|(k, v)| format!("{k:?}{v}"));
    let last = t.last_key_value().map(|(k, v)| format!("{k:?}{v}"));
    let key = t.keys().next_back().map(|k| k[0]);
    t.remove(&[1, 9]);
    format!("{first:?} {last:?} {key:?} {}", t.first_key_value().unwrap().1)
}

pub fn run() -> String {
    [iflet(), back(), kept(), debug(), unwrap(), answered(), hash(), set(), keys(), num(), arrays()].join("\n")
}
