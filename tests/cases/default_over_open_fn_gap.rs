//@ gap: Default for a type over a function
// once_cell's Lazy: a Default for a type over `fn() -> T`, which no struct stands for.
struct Lazy<T, F = fn() -> T> {
    init: F,
    seen: Option<T>,
}

impl<T: Default> Default for Lazy<T> {
    fn default() -> Lazy<T> {
        Lazy { init: T::default, seen: None }
    }
}

fn main() {
    let lazy: Lazy<u32> = Lazy { init: u32::default, seen: None };
    println!("{} {}", (lazy.init)(), lazy.seen.is_none());
}
