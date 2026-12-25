//! Cased characters as iterators, sort_by_cached_key and HashSet::retain.
use std::collections::HashSet;

fn a(s: &str) -> String {
    let mut letters = String::new();
    for c in s.chars() {
        letters.extend(c.to_uppercase().take(1));
    }
    letters
}

fn b(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(first) => {
            let mut up: String = first.to_uppercase().collect();
            up.extend(ch);
            up
        }
        None => String::new(),
    }
}

fn c(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn d(mut v: Vec<(u32, String)>) -> Vec<(u32, String)> {
    v.sort_by_cached_key(|p| (p.1.len(), p.0));
    v
}

fn e(mut s: HashSet<u32>) -> usize {
    s.retain(|x| x % 2 == 0);
    s.len()
}

pub fn run() -> String {
    let v = vec![(3, "aa".to_string()), (1, "b".to_string()), (2, "cc".to_string())];
    format!("{} {} {} {:?} {}", a("héllo ß"), b("ßtraße"), c("AbC-ǅ İ"), d(v), e((0..10).collect()))
}
