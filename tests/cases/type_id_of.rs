//! `TypeId::of` a type parameter, where nothing else of the function needs the type, also through
//! further generic functions, for types Blood has as one.

use std::any::TypeId;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
struct Kind(TypeId);

impl Kind {
    fn of<A: ?Sized + 'static>() -> Self {
        Kind(TypeId::of::<A>())
    }
}

struct Held;

fn is_number<T: 'static>() -> bool {
    Kind::of::<T>() == Kind::of::<u64>()
}

fn inner<T: 'static>(k: Kind) -> bool {
    Kind::of::<T>() == k
}

fn outer<T: 'static>(k: Kind) -> bool {
    inner::<T>(k)
}

pub fn run() -> String {
    let a = Kind::of::<Held>();
    let b = Kind::of::<String>();
    let text = format!("{} {} {} {}", a == Kind::of::<Held>(), a == b, is_number::<u64>(), is_number::<usize>());
    let path = Kind::of::<PathBuf>();
    format!("{text} {} {} {} {}", outer::<String>(b), outer::<PathBuf>(b), outer::<PathBuf>(path), outer::<Box<Held>>(a))
}
