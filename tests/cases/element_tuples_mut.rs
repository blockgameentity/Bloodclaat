//! A loop over `&mut` of a list takes the parts of each element to change them.
struct Seg {
    at: u32,
    len: u32,
}

pub fn run() -> String {
    let mut out = vec![(String::from("a"), 1u32), (String::from("b"), 2)];
    for (name, own) in &mut out {
        name.push('x');
        *own += 10;
    }
    let mut segs = vec![Seg { at: 1, len: 2 }, Seg { at: 5, len: 1 }];
    for Seg { at, len } in segs.iter_mut() {
        *at += *len;
        *len = 0;
    }
    let ends: Vec<(u32, u32)> = segs.iter().map(|s| (s.at, s.len)).collect();
    format!("{out:?} {ends:?}")
}
