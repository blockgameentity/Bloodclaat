struct O { xs: Vec<u64>, ys: Vec<u64>, flag: bool, other: bool }

fn main() {
    let mut out = O { xs: vec![], ys: vec![], flag: false, other: false };
    for k in 0..3u64 {
        let (list, label) = if k == 0 { (&mut out.xs, "x") } else { (&mut out.ys, "yy") };
        list.push(k + label.len() as u64);
    }
    let cap = {
        let (flag, cap) = match out.xs.len() {
            1 => (&mut out.flag, 5u64),
            _ => (&mut out.other, 6),
        };
        if !*flag { *flag = true; }
        cap
    };
    for line in ["a 1", "b 2", "c 3"] {
        let (list, rest) = if let Some((_, rest)) = line.split_once("a ") {
            (&mut out.xs, rest)
        } else if let Some((_, rest)) = line.split_once("b ") {
            (&mut out.ys, rest)
        } else {
            continue;
        };
        list.push(rest.len() as u64 * 100);
    }
    let (first, second) = (&mut out.xs, &mut out.ys);
    first.push(7);
    second.push(8);
    println!("{:?} {:?} {} {} {}", out.xs, out.ys, out.flag, out.other, cap);
    shadowed();
}

// A part of the tuple, or a branch, binds a name that another part or the rest of the block means.
fn shadowed() {
    let mut p: Vec<u64> = vec![];
    let mut q: Vec<u64> = vec![];
    {
        let (p, q) = (&mut q, &mut p);
        p.push(1);
        q.push(2);
    }
    let mut n = 40u64;
    let extra = Some(7u64);
    let (list, step) = match extra {
        Some(n) => (&mut p, n),
        None => (&mut q, 0),
    };
    list.push(step);
    n += step;
    let (v, w) = if n > 0 {
        let q = n * 2;
        (&mut p, q)
    } else {
        (&mut p, 0)
    };
    v.push(w);
    q.push(n);
    println!("{:?} {:?} {}", p, q, n);
}
