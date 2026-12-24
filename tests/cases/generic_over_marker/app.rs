//! A method a derive wrote for a trait the runtime stands in for, used through that trait's bound:
//! the use is a gap where it stands.
//@ gap: bound slotmap::Key

use slotmap::{Key, SlotMap, new_key_type};

new_key_type! {
    pub struct Region;
}

fn number<K: Key>(key: K) -> u64 {
    key.data().as_ffi()
}

pub fn run() -> String {
    let mut held: SlotMap<Region, u32> = SlotMap::with_key();
    let key = held.insert(7);
    format!("{}", number(key))
}
