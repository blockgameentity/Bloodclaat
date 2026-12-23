//! Searching a range that is made on the spot, and one that is kept and moves on.
struct Cursor {
    rest: std::ops::Range<u32>,
}

fn searches(n: u32) -> String {
    let found = (0..n).find(|&i| i * i > 10);
    let any = (1..=n).any(|i| i == 4);
    let all = (2..n).all(|i| i > 1);
    let first = (0..n).find_map(|i| (i > 2).then_some(i * 3));
    let at = (10..20).position(|i| i == 10 + n);
    let folded = (0..n).try_fold(0u32, |v, i| v.checked_add(i));
    let back = (0..n).rfind(|&i| i % 3 == 0);
    let mut some = None;
    (0..n).try_for_each(|i| if i < 5 { Some(()) } else { some = Some(i); None });
    format!("{found:?} {any} {all} {first:?} {at:?} {folded:?} {back:?} {some:?}")
}

pub fn run() -> String {
    let mut c = Cursor { rest: 0..10 };
    let a = c.rest.find(|&i| i == 3);
    let b = c.rest.any(|i| i == 5);
    let n = c.rest.next();
    format!("{} {} {a:?} {b} {n:?}", searches(7), searches(3))
}
