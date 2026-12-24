use std::ops::{RangeFrom, RangeFull, RangeTo, RangeToInclusive};

struct Spans {
    from: RangeFrom<usize>,
    to: RangeTo<usize>,
    all: RangeFull,
    last: RangeToInclusive<usize>,
}

fn pick(list: &[u32], spans: &Spans) -> String {
    let a = &list[spans.from.clone()];
    let b = &list[spans.to];
    let c = &list[spans.all];
    let d = &list[spans.last];
    format!("{a:?} {b:?} {} {d:?}", c.len())
}

fn has(spans: &Spans, x: usize) -> u32 {
    let mut found = 0;
    if spans.from.contains(&x) {
        found += 1;
    }
    if spans.to.contains(&x) {
        found += 10;
    }
    if spans.last.contains(&x) {
        found += 100;
    }
    found
}

fn made(at: usize) -> RangeFrom<usize> {
    at..
}

pub fn run() -> String {
    let list = [1, 2, 3, 4, 5];
    let spans = Spans { from: made(2), to: ..3, all: .., last: ..=3 };
    let mut out = pick(&list, &spans);
    for x in 0..5 {
        out.push_str(&format!(" {}", has(&spans, x)));
    }
    out.push_str(&format!(" {}", spans.from.start + spans.to.end + spans.last.end));
    let shut = -2..=9i32;
    out.push_str(&format!(" {:?} {:?} {:?} {:?}", spans.from, spans.to, spans.all, spans.last));
    out.push_str(&format!(" {:?} {:04x?} {:>3?}", shut, 10..=255u32, vec![1..3u8, 4..5]));
    out
}
