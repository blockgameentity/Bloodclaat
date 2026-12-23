use std::fmt::Write;

fn next(log: &mut Vec<u32>, v: u32) -> u32 {
    log.push(v);
    v
}

pub fn run() -> String {
    let mut out = String::new();
    let mut log = Vec::new();
    let (mut a, mut b, mut c) = (1u32, 2u32, 3u32);
    for first in [true, false] {
        *(if first { &mut a } else { &mut b }) += 10;
        *(if first { &mut b } else { &mut a }) = a + b;
        *(if next(&mut log, 5) > 4 && first { &mut a } else if first { &mut b } else { &mut c }) += next(&mut log, 7);
        *(if first {
            log.push(1);
            &mut c
        } else {
            &mut a
        }) ^= next(&mut log, 9);
    }
    let mut s = String::from("x");
    let mut t = String::from("y");
    *(if a > b { &mut s } else { &mut t }) = format!("{a}");
    writeln!(out, "{a} {b} {c} {s} {t} {log:?}").unwrap();
    out
}
