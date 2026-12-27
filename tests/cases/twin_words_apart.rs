//! `usize` and `u64` are one type to Blood, and these impls of theirs do not do the same: a generic
//! call behind the bound is copied for the second, however deep it stands.

trait Named: Copy {
    fn name(self) -> &'static str;
}

macro_rules! named {
    ($t:ty) => {
        impl Named for $t {
            fn name(self) -> &'static str {
                stringify!($t)
            }
        }
    };
}
named!(u64);
named!(usize);

fn name<T: Named>(value: T) -> &'static str {
    value.name()
}

fn outer<T: Named>(value: T, times: usize) -> String {
    let mut out = String::new();
    for _ in 0..times {
        out.push_str(name(value));
    }
    out
}

fn main() {
    println!("{} {}", outer(1u64, 2), outer(2usize, 2));
    println!("{} {}", name(1u64), name(2usize));
}
