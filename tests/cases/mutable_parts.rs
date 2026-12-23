//! Mutable parts of lists: passed on, held, split and looked up, with the writes seen by the owner.

fn bump(part: &mut [u32], by: u32) {
    for x in part.iter_mut() {
        *x += by;
    }
}

fn passed(v: &mut Vec<u32>) {
    bump(&mut v[2..6], 100);
}

fn held(v: &mut Vec<u32>) {
    let part = &mut v[1..4];
    part[0] += 1000;
    let n = part.len() as u32;
    part[2] = n;
    bump(part, 5);
}

fn split(v: &mut Vec<u32>) {
    let (a, b) = v.split_at_mut(4);
    a[0] += b[0];
    b[1] = a.len() as u32 + b.len() as u32;
    bump(b, 7);
}

fn chunks(v: &mut Vec<u32>) {
    for c in v.chunks_mut(3) {
        c[0] += c.len() as u32 * 10000;
    }
    for c in v.chunks_exact_mut(4) {
        c.swap(0, 3);
    }
}

struct Rows {
    cells: Vec<u32>,
}

impl Rows {
    fn halve(&mut self, at: usize) {
        let (_, rest) = self.cells.split_at_mut(2);
        let (mid, end) = rest.split_at_mut(at);
        mid[1] += 100;
        end[0] = end.len() as u32 + mid.len() as u32;
        for x in end.iter_mut() {
            *x += 1;
        }
    }
}

fn ranged(v: &mut Vec<u32>, at: usize) -> bool {
    if let Some(part) = v.get_mut(at..at + 2) {
        part[1] += 9;
        true
    } else {
        false
    }
}

fn one(v: &mut Vec<u32>, at: usize) {
    if let Some(x) = v.get_mut(at) {
        *x += 3;
    }
}

fn part_iter(v: &mut Vec<u32>) {
    for x in v[5..].iter_mut() {
        *x *= 2;
    }
    for (i, x) in v[..3].iter_mut().enumerate() {
        *x += i as u32;
    }
    v[3..6].fill(1);
    v[6..9].copy_from_slice(&[4, 5, 6]);
    v[0..5].reverse();
    v[2..].sort();
}

pub fn run() -> String {
    let mut v: Vec<u32> = (0..12).collect();
    let mut out = String::new();
    passed(&mut v);
    out += &format!("{v:?}\n");
    held(&mut v);
    out += &format!("{v:?}\n");
    split(&mut v);
    out += &format!("{v:?}\n");
    chunks(&mut v);
    out += &format!("{v:?}\n");
    out += &format!("{} {}\n", ranged(&mut v, 10), ranged(&mut v, 11));
    let mut rows = Rows { cells: v.clone() };
    rows.halve(3);
    out += &format!("{:?}\n", rows.cells);
    one(&mut v, 0);
    one(&mut v, 99);
    out += &format!("{v:?}\n");
    part_iter(&mut v);
    out += &format!("{v:?}\n");
    out
}
