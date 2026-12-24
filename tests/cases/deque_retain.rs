// `VecDeque::retain` keeps the order, and ASCII case methods handed to an adapter.
use std::collections::VecDeque;

pub fn run() -> String {
    let mut q: VecDeque<u32> = [3, 4, 5, 6].into_iter().collect();
    q.push_front(2);
    q.push_front(1);
    let mut seen = Vec::new();
    q.retain(|x| {
        seen.push(*x);
        x % 3 != 0
    });
    let left: Vec<u32> = q.iter().copied().collect();
    let mut s: VecDeque<String> = ["a", "bb", "c"].iter().map(|s| s.to_string()).collect();
    s.retain(|t| t.len() == 1);
    let kept: Vec<String> = s.iter().cloned().collect();
    let low: Vec<String> = "Ab CD".split(' ').map(str::to_ascii_lowercase).collect();
    let up: Vec<String> = "Ab cd".split(' ').map(str::to_ascii_uppercase).collect();
    format!("{seen:?} {left:?} {kept:?} {low:?} {up:?} {}", q.front().copied().unwrap_or(0))
}
