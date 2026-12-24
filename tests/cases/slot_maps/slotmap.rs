//! A stand-in for `slotmap`, with the paths its `SlotMap`, `KeyData` and `new_key_type!` have.

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct KeyData {
    idx: u32,
    version: u32,
}

impl KeyData {
    pub fn as_ffi(self) -> u64 {
        (u64::from(self.version) << 32) | u64::from(self.idx)
    }
}

pub trait Key: From<KeyData> + Copy {
    fn data(&self) -> KeyData;
}

#[macro_export]
macro_rules! new_key_type {
    ($vis:vis struct $name:ident;) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        $vis struct $name($crate::KeyData);

        impl From<$crate::KeyData> for $name {
            fn from(k: $crate::KeyData) -> Self {
                $name(k)
            }
        }

        impl $crate::Key for $name {
            fn data(&self) -> $crate::KeyData {
                self.0
            }
        }
    };
}

pub mod basic {
    use crate::{Key, KeyData};

    pub struct SlotMap<K: Key, V> {
        slots: Vec<(u32, Option<V>)>,
        free: Vec<u32>,
        len: usize,
        of: std::marker::PhantomData<K>,
    }

    impl<K: Key, V> SlotMap<K, V> {
        pub fn with_key() -> Self {
            SlotMap { slots: Vec::new(), free: Vec::new(), len: 0, of: std::marker::PhantomData }
        }
        pub fn insert(&mut self, value: V) -> K {
            let idx = self.free.pop().unwrap_or_else(|| {
                self.slots.push((0, None));
                self.slots.len() as u32
            });
            let slot = &mut self.slots[idx as usize - 1];
            slot.0 |= 1;
            slot.1 = Some(value);
            self.len += 1;
            K::from(KeyData { idx, version: slot.0 })
        }
        fn at(&self, key: K) -> Option<usize> {
            let k = key.data();
            let at = k.idx as usize - 1;
            (self.slots.get(at)?.0 == k.version).then_some(at)
        }
        pub fn remove(&mut self, key: K) -> Option<V> {
            let at = self.at(key)?;
            self.slots[at].0 += 1;
            self.free.push(at as u32 + 1);
            self.len -= 1;
            self.slots[at].1.take()
        }
        pub fn get(&self, key: K) -> Option<&V> {
            self.slots[self.at(key)?].1.as_ref()
        }
        pub fn get_mut(&mut self, key: K) -> Option<&mut V> {
            let at = self.at(key)?;
            self.slots[at].1.as_mut()
        }
        pub fn contains_key(&self, key: K) -> bool {
            self.at(key).is_some()
        }
        pub fn len(&self) -> usize {
            self.len
        }
        pub fn is_empty(&self) -> bool {
            self.len == 0
        }
    }

    impl<K: Key, V> std::ops::Index<K> for SlotMap<K, V> {
        type Output = V;
        fn index(&self, key: K) -> &V {
            self.get(key).unwrap()
        }
    }
}

pub use basic::SlotMap;
