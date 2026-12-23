//! `Vec`, slices and arrays: copying, filling, searching, sorting and resizing.
use std::collections::VecDeque;
#[derive(Clone, Copy, PartialEq, Eq)]
struct P {
    key: u32,
    at: u32,
}

fn show(out: &mut String, label: &str, xs: &[u32]) {
    out.push_str(label);
    for x in xs {
        out.push_str(&format!(" {x}"));
    }
    out.push_str("\n");
}

fn zero(xs: &mut [u32]) {
    xs.fill(0);
}

fn or_none(o: Option<u32>) -> u32 {
    match o {
        Some(x) => x,
        None => 999,
    }
}

/// A deque pushed and popped at both ends, so both halves get turned round.
fn deques(out: &mut String) {
    let mut d: VecDeque<u64> = VecDeque::new();
    for i in 0..5 {
        d.push_back(i);
        d.push_front(i + 10);
    }
    out.push_str(&format!("deque {} {:?} {:?}\n", d.len(), d.front(), d.back()));
    let a = d.pop_front();
    let b = d.pop_back();
    out.push_str(&format!("{a:?} {b:?} {}\n", d[2]));
    while d.len() > 2 {
        let a = d.pop_back();
        let b = d.pop_back();
        out.push_str(&format!("back {a:?} {b:?} {:?}\n", d.get(1)));
    }
    d.push_front(99);
    out.push_str(&format!("{} {} {:?}\n", d.contains(&99), d.is_empty(), d.get(9)));
    for x in &d {
        out.push_str(&format!("in {x}\n"));
    }
    let copied: VecDeque<u64> = d.iter().map(|x| x * 2).collect();
    let all: Vec<u64> = copied.into_iter().collect();
    out.push_str(&format!("{all:?}\n"));
    let drained: Vec<u64> = d.drain(..).collect();
    out.push_str(&format!("{drained:?} {}\n", d.len()));
    let empty = d.pop_front();
    out.push_str(&format!("{empty:?} {:?}\n", d.back()));
}

pub fn run() -> String {
    let mut out = String::new();
    let mut v = vec![0u32; 3];
    v.extend_from_slice(&[5, 2, 9]);
    v.extend([7u32, 1].iter().copied());
    v.reserve(10);
    show(&mut out, "a", &v);
    v[0..3].copy_from_slice(&[4, 4, 8]);
    zero(&mut v[1..2]);
    show(&mut out, "b", &v);
    out.push_str(&format!(
        "{} {} {} {} {}\n",
        or_none(v.first().copied()),
        or_none(v.last().copied()),
        or_none(v.get(100).copied()),
        v.len(),
        v.is_empty()
    ));
    if let Some(x) = v.get_mut(0) {
        *x += 100;
    }
    if let Some(x) = v.last_mut() {
        *x += 50;
    }
    if let Some(x) = v.first() {
        out.push_str(&format!("first {x}\n"));
    }
    v.sort();
    show(&mut out, "c", &v);
    match v.binary_search(&8) {
        Ok(i) => out.push_str(&format!("at {i}\n")),
        Err(i) => out.push_str(&format!("not at {i}\n")),
    }
    match v.binary_search(&3) {
        Ok(i) => out.push_str(&format!("at {i}\n")),
        Err(i) => out.push_str(&format!("not at {i}\n")),
    }
    v.reverse();
    let end = v.len() - 1;
    v.swap(0, end);
    show(&mut out, "d", &v);
    v.dedup();
    v.retain(|&x| x % 2 == 0);
    show(&mut out, "e", &v);
    v.insert(1, 33);
    let gone = v.remove(0);
    let popped = or_none(v.pop());
    out.push_str(&format!("{gone} {popped}\n"));
    v.resize(5, 6);
    v.truncate(4);
    let mut w = v.to_vec();
    w.append(&mut v);
    out.push_str(&format!("{} {}\n", v.len(), w.len()));
    w.clear();
    w.extend(&[3, 1, 2]);
    w.sort_unstable_by(|a, b| b.cmp(a));
    show(&mut out, "f", &w);
    let mut ps = Vec::new();
    for i in 0..6u32 {
        ps.push(P { key: (7 - i) % 3, at: i });
    }
    ps.sort_by_key(|p| p.key);
    for p in &ps {
        out.push_str(&format!("{}:{} ", p.key, p.at));
    }
    ps.sort_by(|a, b| b.key.cmp(&a.key).then(b.at.cmp(&a.at)));
    for p in &ps {
        out.push_str(&format!("{}:{} ", p.key, p.at));
    }
    out.push_str("\n");
    out.push_str(&format!("{} {}\n", ps.contains(&P { key: 0, at: 1 }), w.contains(&2)));
    out.push_str(&format!("{} {}\n", w.starts_with(&[3, 2]), w.ends_with(&[3])));
    let (l, r) = w.split_at(1);
    show(&mut out, "l", l);
    show(&mut out, "r", r);
    let joined = [w.as_slice(), &[8, 8]].concat();
    show(&mut out, "g", &joined);
    let mut arr = [1u32, 2, 3, 4, 5];
    arr.copy_within(0..3, 2);
    arr.rotate_left(1);
    show(&mut out, "h", &arr);
    let drained: u32 = w.drain(..2).count() as u32;
    show(&mut out, "i", &w);
    out.push_str(&format!("{drained}\n"));
    deques(&mut out);
    out
}
