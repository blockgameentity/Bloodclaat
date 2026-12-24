//! A stand-in for `bitvec`, none of which is translated: the operations the case uses, a byte per bit.

pub mod order {
    #[derive(Clone, PartialEq)]
    pub struct Lsb0;
}

pub mod slice {
    use std::marker::PhantomData;

    #[derive(Clone, PartialEq)]
    pub struct BitSlice<T, O> {
        pub(crate) bits: Vec<bool>,
        pub(crate) told: PhantomData<(T, O)>,
    }

    impl<T, O> BitSlice<T, O> {
        pub fn len(&self) -> usize {
            self.bits.len()
        }
        pub fn is_empty(&self) -> bool {
            self.bits.is_empty()
        }
        pub fn set(&mut self, i: usize, value: bool) {
            self.bits[i] = value;
        }
        pub fn fill(&mut self, value: bool) {
            for bit in self.bits.iter_mut() {
                *bit = value;
            }
        }
        pub fn get(&self, i: usize) -> Option<&bool> {
            self.bits.get(i)
        }
        pub fn count_ones(&self) -> usize {
            self.bits.iter().filter(|b| **b).count()
        }
        pub fn any(&self) -> bool {
            self.bits.iter().any(|b| *b)
        }
        pub fn all(&self) -> bool {
            self.bits.iter().all(|b| *b)
        }
        pub fn not_any(&self) -> bool {
            !self.any()
        }
        pub fn first_one(&self) -> Option<usize> {
            self.bits.iter().position(|b| *b)
        }
        pub fn first_zero(&self) -> Option<usize> {
            self.bits.iter().position(|b| !*b)
        }
    }

    impl<T, O> std::ops::Index<usize> for BitSlice<T, O> {
        type Output = bool;
        fn index(&self, i: usize) -> &bool {
            &self.bits[i]
        }
    }
}

pub mod vec {
    use crate::order::Lsb0;
    use crate::slice::BitSlice;
    use std::marker::PhantomData;

    #[derive(PartialEq)]
    pub struct BitVec<T = usize, O = Lsb0> {
        all: BitSlice<T, O>,
    }

    impl<T, O> BitVec<T, O> {
        pub fn new() -> Self {
            BitVec { all: BitSlice { bits: Vec::new(), told: PhantomData } }
        }
        pub fn repeat(value: bool, len: usize) -> Self {
            BitVec { all: BitSlice { bits: vec![value; len], told: PhantomData } }
        }
        pub fn push(&mut self, value: bool) {
            self.all.bits.push(value);
        }
        pub fn pop(&mut self) -> Option<bool> {
            self.all.bits.pop()
        }
        pub fn resize(&mut self, len: usize, value: bool) {
            self.all.bits.resize(len, value);
        }
        pub fn truncate(&mut self, len: usize) {
            self.all.bits.truncate(len);
        }
        pub fn clear(&mut self) {
            self.all.bits.clear();
        }
    }

    impl<T, O> Clone for BitVec<T, O> {
        fn clone(&self) -> Self {
            BitVec { all: BitSlice { bits: self.all.bits.clone(), told: PhantomData } }
        }
    }

    impl<T, O> std::ops::Deref for BitVec<T, O> {
        type Target = BitSlice<T, O>;
        fn deref(&self) -> &BitSlice<T, O> {
            &self.all
        }
    }

    impl<T, O> std::ops::DerefMut for BitVec<T, O> {
        fn deref_mut(&mut self) -> &mut BitSlice<T, O> {
            &mut self.all
        }
    }

    impl<T, O> std::ops::Index<usize> for BitVec<T, O> {
        type Output = bool;
        fn index(&self, i: usize) -> &bool {
            &self.all.bits[i]
        }
    }
}

#[macro_export]
macro_rules! bitvec {
    ($value:expr; $len:expr) => {
        $crate::vec::BitVec::<usize, $crate::order::Lsb0>::repeat($value != 0, $len)
    };
}

pub mod prelude {
    pub use crate::bitvec;
    pub use crate::order::Lsb0;
    pub use crate::slice::BitSlice;
    pub use crate::vec::BitVec;
}
