//! Iterator chains: adapters, consumers, maps, sets, ranges and the crate's own iterator,
//! with side effects that only come out right if closures run as lazily as Rust runs them.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

struct Count {
    at: u32,
    to: u32,
}

impl Iterator for Count {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.at >= self.to {
            return None;
        }
        self.at += 1;
        Some(self.at)
    }
}

fn line(out: &mut String, label: &str, xs: &[u64]) {
    out.push_str(label);
    for x in xs {
        out.push_str(&format!(" {x}"));
    }
    out.push_str("\n");
}

fn opt(o: Option<u64>) -> u64 {
    match o {
        Some(x) => x,
        None => 999,
    }
}

fn half(x: u64) -> Option<u64> {
    if x % 2 == 0 { Some(x / 2) } else { None }
}

/// Chains held in locals: built at the `let`, run where they are consumed.
fn stored(out: &mut String) {
    let mut v: Vec<u64> = (1..12).collect();
    let mut bound = 4usize;
    let range = (0..bound).map(|i| i as u64 * 10);
    bound += 100;
    let tens: Vec<u64> = range.collect();
    line(out, "stored range", &tens);
    out.push_str(&format!("{bound}\n"));

    let mut seen = Vec::new();
    let lazy = v.iter().map(|&x| x * 2).inspect(|&x| seen.push(x)).filter(|x| x % 3 == 0);
    out.push_str("built\n");
    for x in lazy {
        out.push_str(&format!("got {x}\n"));
        if x > 10 {
            break;
        }
    }
    line(out, "pulled", &seen);

    let mut chunks = v.chunks_exact(4);
    let tail = chunks.remainder();
    line(out, "tail", tail);
    for c in &mut chunks {
        line(out, "chunk", c);
    }
    line(out, "tail again", chunks.remainder());

    let mut pieces = v.chunks_exact_mut(3);
    for p in &mut pieces {
        line(out, "three", p);
    }
    let left = pieces.into_remainder();
    line(out, "left", left);

    let flat = v.iter().take(3).flat_map(|&x| [x, x + 1]);
    let total: u64 = flat.sum();
    out.push_str(&format!("flat {total}\n"));
}

/// Iterators stepped by hand.
fn stepping(out: &mut String) {
    let v = vec![3u64, 1, 4, 1, 5, 9, 2, 6];
    let mut args = v.clone().into_iter();
    let first = opt(args.next());
    let second = opt(args.next());
    out.push_str(&format!("{first} {second} {}\n", args.len()));
    for x in &mut args {
        if x == 9 {
            break;
        }
    }
    out.push_str(&format!("{}\n", opt(args.next())));
    let rest: Vec<u64> = args.collect();
    line(out, "rest", &rest);

    let mut p = v.iter().copied().peekable();
    while let Some(&x) = p.peek() {
        if x > 4 {
            break;
        }
        p.next();
        out.push_str(&format!("low {x}\n"));
    }
    let taken: Vec<u64> = p.by_ref().take(2).collect();
    line(out, "taken", &taken);
    out.push_str(&format!("{}\n", opt(p.next())));

    let mut chars = "né!".chars();
    let head = chars.next().map(|c| c as u64);
    let tail: String = chars.collect();
    out.push_str(&format!("{} {tail}\n", opt(head)));
    out.push_str(&format!("{}\n", opt(v.iter().skip(2).filter(|&&x| x > 4).copied().next())));
}

/// Text split once and then stepped, or walked twice.
fn words(out: &mut String) {
    let text = String::from("run 12  7 end\nsecond line");
    let mut lines = text.lines();
    let first = lines.next().unwrap_or_default();
    let mut words = first.split_whitespace();
    let head = words.next().unwrap_or_default();
    let a = words.next().and_then(|v| v.parse::<u64>().ok());
    let b: u64 = words.next().unwrap_or("0").parse().unwrap_or(1);
    out.push_str(&format!("{head} {} {b}\n", opt(a)));
    for w in words {
        out.push_str(&format!("left {w}\n"));
    }
    for l in lines {
        let mut parts = l.split(' ');
        while let Some(p) = parts.next() {
            out.push_str(&format!("part {p}\n"));
        }
    }
    let spaced = first.split(' ');
    let n = spaced.filter(|p| p.is_empty()).count();
    out.push_str(&format!("{n}\n"));
}
/// Unchecked indexing, read and written.
fn unchecked(out: &mut String) {
    let mut v = vec![5u64, 6, 7, 8];
    let at = 2usize;
    unsafe {
        *v.get_unchecked_mut(at) += 100;
        *v.get_unchecked_mut(0) = *v.get_unchecked(at);
    }
    line(out, "unchecked", unsafe { v.get_unchecked(1..) });
    out.push_str(&format!("{}\n", unsafe { *v.get_unchecked(0) }));
}

pub fn run()
 -> String {
    let mut out = String::new();
    let v: Vec<u64> = vec![3, 1, 4, 1, 5, 9, 2, 6];

    let mut seen = Vec::new();
    let a: Vec<u64> = v
        .iter()
        .map(|&x| {
            seen.push(x);
            x * 10
        })
        .filter(|&x| x > 10)
        .take(3)
        .collect();
    line(&mut out, "take", &a);
    line(&mut out, "seen", &seen);

    let b: Vec<u64> = v.iter().copied().rev().skip(2).step_by(2).collect();
    line(&mut out, "rev", &b);
    let c: Vec<u64> = v.iter().enumerate().filter(|(i, _)| *i % 2 == 0).map(|(i, &x)| i as u64 * 100 + x).collect();
    line(&mut out, "enumerate", &c);
    let d: Vec<u64> = v.iter().zip(v.iter().skip(1)).map(|(&x, &y)| x * 10 + y).collect();
    line(&mut out, "zip", &d);
    let e: Vec<u64> = v.chunks(3).map(|p| p.iter().sum::<u64>()).collect();
    line(&mut out, "chunks", &e);
    let f: Vec<u64> = v.windows(3).map(|p| p[0] * 100 + p[2]).collect();
    line(&mut out, "windows", &f);
    let g: Vec<u64> = v.chunks_exact(3).map(|p| p[1]).collect();
    line(&mut out, "exact", &g);
    let h: Vec<u64> = (0..4u64).flat_map(|i| (0..i).map(move |j| i * 10 + j)).collect();
    line(&mut out, "flat", &h);
    let i: Vec<u64> = v.iter().take(3).chain(v.iter().take(2)).copied().collect();
    line(&mut out, "chain", &i);
    let j: Vec<u64> = v.iter().skip_while(|&&x| x < 4).filter_map(|&x| half(x)).collect();
    line(&mut out, "skip_while", &j);
    let nested = vec![vec![1u64, 2], vec![], vec![3]];
    let k: Vec<u64> = nested.iter().flatten().copied().collect();
    line(&mut out, "flatten", &k);

    out.push_str(&format!(
        "{} {} {} {}\n",
        v.iter().count(),
        v.iter().sum::<u64>(),
        v.iter().map(|&x| x + 1).product::<u64>(),
        v.iter().fold(0u64, |acc, &x| acc * 3 + x)
    ));
    out.push_str(&format!(
        "{} {} {} {}\n",
        opt(v.iter().copied().max()),
        opt(v.iter().copied().min()),
        opt(v.iter().copied().last()),
        opt(v.iter().copied().nth(3))
    ));
    out.push_str(&format!(
        "{} {} {}\n",
        opt(v.iter().copied().max_by_key(|&x| x % 5)),
        opt(v.iter().copied().min_by_key(|&x| x % 4)),
        opt(v.iter().copied().reduce(|a, b| a * 2 + b))
    ));
    out.push_str(&format!(
        "{} {} {} {}\n",
        opt(v.iter().position(|&x| x == 5).map(|p| p as u64)),
        opt(v.iter().copied().find(|&x| x > 4)),
        v.iter().any(|&x| x == 9),
        v.iter().all(|&x| x > 1)
    ));
    let halves: Option<Vec<u64>> = [2u64, 4, 6].iter().map(|&x| half(x)).collect();
    let broken: Option<Vec<u64>> = [2u64, 3, 6].iter().map(|&x| half(x)).collect();
    match halves {
        Some(h) => line(&mut out, "halves", &h),
        None => out.push_str("none\n"),
    }
    out.push_str(&format!("{}\n", broken.is_none()));

    let mut bumped = v.clone();
    for x in bumped.iter_mut() {
        *x += 1;
    }
    for (i, x) in bumped.iter_mut().enumerate() {
        *x += i as u64;
    }
    line(&mut out, "mut", &bumped);
    let mut more = vec![7u64];
    more.extend(v.iter().filter(|&&x| x > 3).map(|&x| x * 2));
    line(&mut out, "extend", &more);

    let mut counts: HashMap<u64, u64> = HashMap::new();
    for &x in &v {
        *counts.entry(x % 3).or_insert(0) += x;
    }
    let mut groups: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for &x in &v {
        groups.insert(x % 4, vec![x]);
    }
    let mut keys: Vec<u64> = counts.keys().copied().collect();
    keys.sort();
    line(&mut out, "keys", &keys);
    for k in &keys {
        out.push_str(&format!("{}={} ", k, opt(counts.get(k).copied())));
    }
    out.push_str("\n");
    for (k, g) in &groups {
        out.push_str(&format!("{}:{} ", k, g[0]));
    }
    out.push_str("\n");
    if let Some(x) = counts.get_mut(&0) {
        *x += 1000;
    }
    let total: u64 = counts.values().sum();
    out.push_str(&format!("{} {} {}\n", total, counts.len(), counts.contains_key(&7)));
    counts.remove(&0);
    out.push_str(&format!("{}\n", counts.len()));

    let mut set = HashSet::new();
    let fresh: Vec<u64> = v.iter().copied().filter(|&x| set.insert(x)).collect();
    line(&mut out, "fresh", &fresh);
    let ordered: BTreeSet<u64> = v.iter().copied().collect();
    let sorted: Vec<u64> = ordered.iter().copied().collect();
    line(&mut out, "set", &sorted);

    let r = 2..6usize;
    line(&mut out, "range", &v[r.clone()]);
    let mut from_range = Vec::new();
    for i in r.clone() {
        from_range.push(i as u64);
    }
    line(&mut out, "walk", &from_range);
    out.push_str(&format!("{} {} {}\n", r.contains(&5), r.start, r.len()));

    let mut n = 0u64;
    for x in (Count { at: 0, to: 4 }) {
        n = n * 10 + x as u64;
    }
    let squares: Vec<u64> = Count { at: 0, to: 9 }.map(|x| (x * x) as u64).take_while(|&x| x < 30).collect();
    out.push_str(&format!("{n}\n"));
    line(&mut out, "own", &squares);

    let text = "héllo";
    let codes: Vec<u64> = text.chars().map(|c| c as u64).collect();
    line(&mut out, "chars", &codes);
    let back: String = text.chars().filter(|&c| c != 'l').collect();
    out.push_str(&back);
    stored(&mut out);
    stepping(&mut out);
    words(&mut out);
    unchecked(&mut out);
    out
}
