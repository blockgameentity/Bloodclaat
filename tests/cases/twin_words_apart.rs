//! `usize` and `u64` are one type to Blood, and these impls of theirs do not do the same: a generic
//! call behind the bound would run the first for both.
//@ gap: a generic call that would run a trait's impl for another type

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

fn main() {
    println!("{} {}", name(1u64), name(2usize));
}
