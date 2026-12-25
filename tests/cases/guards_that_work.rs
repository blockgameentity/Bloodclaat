// Guards that compute: a call of std with a bound, a slice of a slice, a number made of a
// boolean, a lookup by a part, and a comparison of lists.

use std::collections::HashMap;

const TWO: &[&str] = &["add", "sub"];

fn attempts(prev: &Vec<u32>, words: &Vec<u32>) -> u32 {
    match prev.len() {
        2 if prev == words => 7,
        _ => 0,
    }
}

fn sources(opcode: u32, name: &str) -> u64 {
    match opcode {
        _ if opcode >= 0x180 && opcode < 0x200 => 1,
        _ if TWO.contains(&name) => 2,
        _ => 3,
    }
}

fn full(v: u64, wave64: bool) -> u32 {
    match v {
        0 => 0,
        _ if v == u64::MAX >> (32 * u32::from(!wave64)) => 1,
        _ => 2,
    }
}

fn targets(op: u32, words: &[u32], at: usize, end: usize) -> Vec<u32> {
    match op {
        249 if !words[at + 1..end].is_empty() => vec![words[at + 1..end][0]],
        250 if words[at + 1..end].len() >= 3 => vec![words[at + 1..end][1], words[at + 1..end][2]],
        _ => Vec::new(),
    }
}

fn built(op: u32, m: &[u32], at: usize, of: &HashMap<u32, u32>) -> u32 {
    match op {
        61 if of.get(&m[at..at + 4][3]) == Some(&27) => 1,
        61 if m.iter().position(|&w| w == op).is_some() => 2,
        62 if m[1..].len() > 2 => 3,
        _ => 0,
    }
}

fn tail(f: &[u32]) -> u32 {
    match f {
        _ if f.len() >= 1 && f[1..].len() > 2 => f[0] + f[1..][2],
        _ => 0,
    }
}

pub fn run() -> String {
    let words = [1u32, 2, 3, 61, 9];
    let of = HashMap::from([(61, 27)]);
    let known = vec![1u32, 2];
    format!(
        "{} {} {} {} {} {:?} {:?} {:?} {} {} {} {} {}",
        sources(0x181, "add"),
        sources(1, "sub"),
        sources(1, "mul"),
        full(u64::MAX, true),
        full(0xffff_ffff, false),
        targets(249, &words, 0, 5),
        targets(250, &words, 0, 4),
        targets(250, &words, 0, 3),
        built(61, &words, 0, &of),
        built(61, &[61, 0, 0, 0], 0, &of),
        built(62, &words, 0, &of),
        tail(&words),
        attempts(&known, &vec![1, 2]),
    )
}
