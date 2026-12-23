//! Closures that a function returns, and function values computed before they are used.

pub struct Table {
    keys: Vec<u32>,
    log: Vec<u32>,
}

/// Returns a closure over borrows: the hashbrown `equivalent_key` shape.
fn same<'a>(want: &'a u32, keys: &'a Vec<u32>) -> impl Fn(u32) -> bool + 'a {
    move |i| keys[i as usize] == *want
}

fn scaled(by: u32) -> impl Fn(u32) -> u32 {
    move |v| {
        if v == 0 {
            return 7;
        }
        v * by
    }
}

fn first(log: &mut Vec<u32>, n: u32, eq: impl Fn(u32) -> bool) -> u32 {
    for i in 0..n {
        log.push(i);
        if eq(i) {
            return i;
        }
    }
    n
}

fn twice(f: impl Fn(u32) -> u32, v: u32) -> u32 {
    f(f(v))
}

impl Table {
    fn find(&mut self, want: u32) -> u32 {
        first(&mut self.log, 3, same(&want, &self.keys))
    }

    fn find_bound(&mut self, want: &u32) -> u32 {
        let eq = same(want, &self.keys);
        let a = first(&mut self.log, 3, &eq);
        let b = if eq(0) { 100 } else { 200 };
        a + b
    }
}

fn double(v: u32) -> u32 {
    v * 2
}

fn negate(v: u32) -> u32 {
    100 - v
}

fn pick(log: &mut Vec<u32>, which: u32) -> fn(u32) -> u32 {
    log.push(1000 + which);
    if which == 0 { double } else { negate }
}

fn number(log: &mut Vec<u32>, v: u32) -> Option<u32> {
    log.push(v);
    if v == 0 { None } else { Some(v) }
}

struct Wrapper<T>(T);

impl<T: Copy> Wrapper<T> {
    fn get(&self) -> T {
        self.0
    }
}

fn apply_all<O: Clone + Fn(u32) -> u32>(op: O, v: u32, depth: u32) -> u32 {
    if depth == 0 { v } else { apply_all(op.clone(), op(v), depth - 1) }
}

fn any(n: u32, mut f: impl FnMut(u32) -> bool) -> bool {
    let mut found = false;
    for i in 0..n {
        found = found || f(i);
    }
    found
}

fn past(n: u32, mut is_match: impl FnMut(u32) -> bool) -> bool {
    let shifted = move |i: u32| is_match(i + 1);
    any(n, shifted)
}

pub fn run() -> String {
    let mut out = String::new();
    let mut t = Table { keys: vec![5, 6, 7], log: Vec::new() };
    out.push_str(&format!("{} {} {}\n", t.find(6), t.find(9), t.find_bound(&5)));
    out.push_str(&format!("log {:?}\n", t.log));

    let s = scaled(3);
    out.push_str(&format!("{} {} {}\n", s(2), s(0), twice(&s, 4)));
    out.push_str(&format!("{:?} {}\n", Some(5).map(scaled(10)), twice(scaled(2), 0)));

    let mut log = Vec::new();
    let a = number(&mut log, 3).map(pick(&mut log, 0));
    let b = number(&mut log, 0).map(pick(&mut log, 1));
    let c = number(&mut log, 4).and_then(|v| Some(v + 1)).map(pick(&mut log, 1));
    out.push_str(&format!("{:?} {:?} {:?} {:?}\n", a, b, c, log));

    let w: Vec<u32> = vec![Wrapper(4u32), Wrapper(8)].iter().map(Wrapper::get).collect();
    out.push_str(&format!("{:?} {}\n", w, apply_all(|x| x * 3, 2, 3)));
    let mut seen = 0;
    let hit = past(5, |i| {
        seen += i;
        i == 3
    });
    out.push_str(&format!("{hit} {seen}\n"));
    out
}
