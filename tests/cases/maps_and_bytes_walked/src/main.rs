//@ file-has: main.blood in entries
//@ file-has: main.blood in std.bytes.of_str(
//@ file-lacks: main.blood  in 0..
// The entries of an ordered map and the bytes of a text are walked by `for` itself, in Rust's order, to where Rust stops.
use std::collections::BTreeMap;
#[derive(Clone, Debug)]
struct Node { mac: Option<String>, cores: u32 }
fn plain(s: &str) -> bool { !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) }
fn sum(s: &str) -> u32 { let mut n = 0u32; for b in s.bytes() { n = n * 3 % 1009 + u32::from(b); } n }
fn spaces(s: &str) -> usize { s.bytes().filter(|b| *b == b' ').count() }
fn wakes(m: &BTreeMap<String, Node>) -> Vec<String> { m.iter().filter(|(_, n)| n.mac.is_some()).map(|(name, n)| format!("{name}:{}", n.cores)).collect() }
fn widest(m: &BTreeMap<String, Node>, least: u32) -> Option<String> { m.iter().filter(|(_, n)| n.cores >= least).max_by_key(|(_, n)| n.cores).map(|(k, _)| k.clone()) }
fn total(m: &BTreeMap<String, Node>) -> u32 { m.values().map(|n| n.cores).sum() }
fn first_with(m: &BTreeMap<String, Node>, cores: u32, seen: &mut Vec<String>) -> bool {
    for (name, node) in m {
        seen.push(name.clone());
        if node.cores == cores { return true; }
    }
    false
}

fn main() {
    let mut m = BTreeMap::new();
    for (name, cores, mac) in [("c", 4, None), ("a", 8, Some("01:02")), ("b", 8, Some("03:04"))] {
        m.insert(name.to_string(), Node { mac: mac.map(String::from), cores });
    }
    println!("{} {} {} {}", plain("a-b.c"), plain("a b"), plain(""), plain("é"));
    println!("{} {} {}", sum("héllo"), sum(""), spaces(" a b "));
    println!("{:?} {:?} {:?} {}", wakes(&m), widest(&m, 5), widest(&m, 9), total(&m));
    let mut seen = vec![];
    println!("{} {} {:?}", first_with(&m, 8, &mut seen), first_with(&m, 1, &mut seen), seen);
    let mut names: Vec<(u32, String)> = m.iter().map(|(k, n)| (n.cores, k.clone())).collect();
    names.sort();
    println!("{names:?} {:?}", m.get("a").and_then(|n| n.mac.as_deref()));
}
