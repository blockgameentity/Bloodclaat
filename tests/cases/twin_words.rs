//! `usize` and `u64` are one type to Blood, as `isize` and `i64` are, and so are `State`'s impls of
//! one trait at two arguments. A generic function may call behind a bound where the impls do the
//! same, or are told apart by the trait's arguments.

trait Count: Copy {
    fn twice(self) -> u64;
    fn most(self) -> Self;
}

macro_rules! count {
    ($t:ty) => {
        impl Count for $t {
            fn twice(self) -> u64 {
                (self as u64).wrapping_mul(2)
            }
            fn most(self) -> Self {
                if self > <$t>::MAX / 2 { <$t>::MAX } else { self * 2 }
            }
        }
    };
}
count!(u64);
count!(usize);
count!(i64);
count!(isize);

trait Takes<E> {
    fn take(&self, event: E) -> u32;
}

struct State {
    base: u32,
}
struct Key(u32);
struct Button(u32);

impl Takes<Key> for State {
    fn take(&self, event: Key) -> u32 {
        self.base + event.0
    }
}

impl Takes<Button> for State {
    fn take(&self, event: Button) -> u32 {
        self.base * event.0
    }
}

fn twice<T: Count>(value: T) -> u64 {
    value.twice()
}

fn most<T: Count>(value: T) -> T {
    value.most()
}

fn send<S: Takes<E>, E>(state: &S, event: E) -> u32 {
    state.take(event)
}

fn main() {
    println!("{} {}", twice(3usize), twice(4u64));
    println!("{} {}", twice(-5isize), twice(6i64));
    println!("{} {}", most(7usize), most(u64::MAX));
    println!("{} {}", most(-8isize), most(9i64));
    let state = State { base: 10 };
    println!("{} {}", send(&state, Key(3)), send(&state, Button(3)));
}
