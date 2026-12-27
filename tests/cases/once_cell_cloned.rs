//! A clone of a `OnceLock` or `OnceCell` is another one, holding a copy of what the first held then.
use std::cell::OnceCell;
use std::sync::{Arc, OnceLock};

fn main() {
    let empty: OnceLock<u32> = OnceLock::new();
    let other = empty.clone();
    println!("{:?} {:?} {:?}", empty.set(1), other.get(), other.set(2));
    println!("{:?} {:?}", empty.get(), other.get());
    let named: OnceCell<String> = OnceCell::new();
    let before = named.clone();
    named.get_or_init(|| "a".to_string());
    let after = named.clone();
    println!("{:?} {:?} {}", before.get(), after.get(), before.get_or_init(|| "b".to_string()));
    let shared = Arc::new(OnceLock::new());
    let same = shared.clone();
    let apart = OnceLock::clone(&shared);
    println!("{:?} {:?} {:?}", shared.set(5u8), same.get(), apart.get());
}
