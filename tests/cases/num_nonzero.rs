//! `NonZero` integers: construction, reading, arithmetic and formatting.
use std::num::{NonZero, NonZeroI32, NonZeroU32, NonZeroU64, NonZeroU8, NonZeroUsize};

struct Holder {
    id: NonZeroU32,
    next: Option<NonZeroU32>,
}

fn counted(calls: &mut u32, x: u32) -> u32 {
    *calls += 1;
    x
}

fn show(out: &mut String, n: Option<NonZeroU32>) {
    match n {
        Some(n) => out.push_str(&format!("{} {} {:?};", n, n.get(), n)),
        None => out.push_str("-;"),
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let mut calls = 0;
    let edges: [u32; 6] = [0, 1, 2, 0x8000_0000, u32::MAX - 1, u32::MAX];
    for i in 0..edges.len() {
        let x = edges[i];
        show(&mut out, NonZeroU32::new(counted(&mut calls, x)));
        show(&mut out, NonZero::new(x).and_then(|n| n.checked_add(1)));
        show(&mut out, NonZero::new(x).map(|n| n.saturating_add(x)));
        show(&mut out, NonZero::new(x).and_then(|n| n.checked_mul(n)));
        if let Some(n) = NonZeroU32::new(x) {
            out.push_str(&format!("{} {} {}", n.leading_zeros(), n.trailing_zeros(), n.count_ones()));
            out.push_str(&format!(" {} {} {}", n.is_power_of_two(), n.ilog2(), n.ilog10()));
            out.push_str(&format!(" {} {}", 1000u32 / n, 1000u32 % n));
            out.push_str(&format!(" {} {}\n", u32::from(n), (n | 6).get()));
        }
    }
    out.push_str(&format!("{}\n", calls));
    let a = unsafe { NonZeroU32::new_unchecked(7) };
    let h = Holder { id: a, next: NonZeroU32::new(0) };
    out.push_str(&format!("{} {} {}\n", h.id, h.next.is_none(), h.id > NonZeroU32::MIN));
    out.push_str(&format!("{} {} {}\n", NonZeroU32::MIN, NonZeroU32::MAX, h.id == a));
    out.push_str(&format!("{} {}\n", NonZeroU8::MAX.get(), NonZeroU64::new(1 << 40).unwrap()));
    out.push_str(&format!("{} {}\n", NonZeroI32::new(-5).unwrap().get().abs(), NonZeroI32::MIN));
    out.push_str(&format!("{}\n", NonZeroUsize::new(64).map_or(0, |n| n.get())));
    for x in [0u32, 9] {
        match NonZeroU32::try_from(x) {
            Ok(n) => out.push_str(&format!("{} ", n)),
            Err(_) => out.push_str("err "),
        }
    }
    out
}
