//! `impl<K, V> Default for &'_ Holder<K, V>` over a type that only wraps a slice, as indexmap's
//! `&Slice<K, V>`: its function has the block's type parameters, called or not.
//!
//@ gap: Slice.from_slice: only named by
//@ gap: Slice.from_mut_slice: only named by
//@ gap: Slice.default_ref: generic function that is copied per type
//@ gap: Default for a reference
//@ gap: write through a `&mut` held in a struct
//@ gap: call to alloc::boxed::from_raw
#[derive(Clone)]
struct Pair<K, V> {
    key: K,
    value: V,
}

#[repr(transparent)]
struct Slice<K, V> {
    entries: [Pair<K, V>],
}

impl<K, V> Slice<K, V> {
    const fn from_slice(entries: &[Pair<K, V>]) -> &Self {
        unsafe { &*(entries as *const [Pair<K, V>] as *const Self) }
    }

    const fn from_mut_slice(entries: &mut [Pair<K, V>]) -> &mut Self {
        unsafe { &mut *(entries as *mut [Pair<K, V>] as *mut Self) }
    }
}

impl<K, V> Default for &'_ Slice<K, V> {
    fn default() -> Self {
        Slice::from_slice(&[])
    }
}

impl<K, V> Default for &'_ mut Slice<K, V> {
    fn default() -> Self {
        Slice::from_mut_slice(&mut [])
    }
}

impl<K, V> Default for Box<Slice<K, V>> {
    fn default() -> Self {
        let none: Box<[Pair<K, V>]> = Box::default();
        unsafe { Box::from_raw(Box::into_raw(none) as *mut Slice<K, V>) }
    }
}

pub fn run() -> String {
    let one = Pair { key: 'a', value: 2u8 };
    let none: &Slice<u8, u8> = Default::default();
    format!("{} {} {}", one.key, one.value, none.entries.len())
}
