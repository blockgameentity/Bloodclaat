#[derive(Clone, Copy)]
pub struct P {
    pub x: u64,
    pub y: u64,
    pub z: u64,
}

fn outer(n: u64) -> u64 {
    let mut total = 0;
    'a: for i in 0..n {
        let mut j = 0;
        'b: while j < n {
            j += 1;
            if j == 3 {
                continue 'a;
            }
            if i == 4 {
                break 'a;
            }
            if j > i {
                break 'b;
            }
            total += 10;
        }
        total += 1;
    }
    total
}

fn found(n: u64) -> u64 {
    let mut i = 0;
    let got = 'search: loop {
        loop {
            i += 1;
            if i * i > n {
                break 'search i;
            }
            if i % 3 == 0 {
                break;
            }
        }
    };
    got
}

fn block(n: u64) -> u64 {
    let v = 'b: {
        if n > 10 {
            break 'b 1;
        }
        let m = n * 2;
        if m > 10 {
            break 'b 2;
        }
        m
    };
    'c: {
        if v == 2 {
            break 'c;
        }
        return v + 100;
    }
    v
}

fn loop_value() -> u64 {
    let mut n = 0;
    loop {
        n += 3;
        if n > 7 {
            break n * 2;
        }
    }
}

fn order(log: &mut Vec<u64>, v: u64) -> u64 {
    log.push(v);
    v
}

pub fn run() -> String {
    let p = P { x: 1, y: 2, z: 3 };
    let q = P { y: 9, ..p };
    let (mut a, mut b) = (1, 2);
    (a, b) = (b, a + b);
    let (c, d) = (a * 2, b * 2);
    let e;
    P { x: e, .. } = q;
    let mut log = Vec::new();
    let r = P { z: order(&mut log, 1), x: order(&mut log, 2), ..P { x: 0, y: order(&mut log, 3), z: 0 } };
    let mut v = vec![1u64, 2, 3];
    v.push(v.len() as u64);
    v[0] += v[v.len() - 1];
    let s = 5u64;
    let s = s * 2;
    let s = {
        let s = s + 1;
        s * 3
    };
    format!(
        "{} {} {} {} {} {} {} {} {a} {b} {c} {d} {e} {} {} {} {} {} {} {} {s} {}",
        outer(6),
        found(50),
        block(3),
        block(7),
        block(20),
        loop_value(),
        q.x,
        q.y,
        r.x,
        r.y,
        r.z,
        log[0],
        log[1],
        log[2],
        v[0],
        q.z,
    )
}
