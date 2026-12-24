//! A stand-in for `ringbuf`, with the paths its `HeapRb` and the two ends of one have.

pub mod storage {
    pub struct Heap<T> {
        pub(crate) of: std::marker::PhantomData<T>,
    }
}

pub mod rb {
    pub mod shared {
        use crate::Arc;
        use std::sync::Mutex;

        pub struct SharedRb<S> {
            pub(crate) items: Mutex<std::collections::VecDeque<f32>>,
            pub(crate) cap: usize,
            pub(crate) storage: std::marker::PhantomData<S>,
        }

        impl<T> SharedRb<crate::storage::Heap<T>> {
            pub fn new(cap: usize) -> Self {
                assert!(cap > 0);
                SharedRb { items: Mutex::new(Default::default()), cap, storage: std::marker::PhantomData }
            }
        }

        impl<T> crate::traits::Split for SharedRb<crate::storage::Heap<T>> {
            type Prod = crate::HeapProd<T>;
            type Cons = crate::HeapCons<T>;
            fn split(self) -> (Self::Prod, Self::Cons) {
                let rb = Arc::new(self);
                (crate::wrap::caching::Caching { rb: rb.clone() }, crate::wrap::caching::Caching { rb })
            }
        }
    }
}

pub mod wrap {
    pub mod caching {
        use crate::rb::shared::SharedRb;
        use crate::storage::Heap;
        use crate::Arc;

        pub struct Caching<R, const P: bool, const C: bool> {
            pub(crate) rb: R,
        }

        impl<const P: bool, const C: bool> crate::traits::Observer for Caching<Arc<SharedRb<Heap<f32>>>, P, C> {
            fn occupied_len(&self) -> usize {
                self.rb.items.lock().unwrap().len()
            }
            fn vacant_len(&self) -> usize {
                self.rb.cap - self.rb.items.lock().unwrap().len()
            }
            fn is_empty(&self) -> bool {
                self.rb.items.lock().unwrap().is_empty()
            }
        }

        impl crate::traits::Producer for Caching<Arc<SharedRb<Heap<f32>>>, true, false> {
            fn push_slice(&mut self, from: &[f32]) -> usize {
                let mut items = self.rb.items.lock().unwrap();
                let n = from.len().min(self.rb.cap - items.len());
                items.extend(&from[..n]);
                n
            }
        }

        impl crate::traits::Consumer for Caching<Arc<SharedRb<Heap<f32>>>, false, true> {
            fn pop_slice(&mut self, into: &mut [f32]) -> usize {
                let mut items = self.rb.items.lock().unwrap();
                let n = into.len().min(items.len());
                for slot in into[..n].iter_mut() {
                    *slot = items.pop_front().unwrap();
                }
                n
            }
            fn clear(&mut self) -> usize {
                let mut items = self.rb.items.lock().unwrap();
                let n = items.len();
                items.clear();
                n
            }
        }
    }
}

pub mod traits {
    pub trait Observer {
        fn occupied_len(&self) -> usize;
        fn vacant_len(&self) -> usize;
        fn is_empty(&self) -> bool;
    }
    pub trait Producer: Observer {
        fn push_slice(&mut self, from: &[f32]) -> usize;
    }
    pub trait Consumer: Observer {
        fn pop_slice(&mut self, into: &mut [f32]) -> usize;
        fn clear(&mut self) -> usize;
    }
    pub trait Split {
        type Prod;
        type Cons;
        fn split(self) -> (Self::Prod, Self::Cons);
    }
}

mod alias {
    use crate::{rb, storage, wrap};
    pub use std::sync::Arc;
    pub type HeapRb<T> = rb::shared::SharedRb<storage::Heap<T>>;
    pub type HeapProd<T> = wrap::caching::Caching<Arc<HeapRb<T>>, true, false>;
    pub type HeapCons<T> = wrap::caching::Caching<Arc<HeapRb<T>>, false, true>;
}
pub use alias::*;
