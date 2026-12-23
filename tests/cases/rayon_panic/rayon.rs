//! A stand-in for rayon, at the paths the real crate has: one item after another.

pub use rayon_core::{ThreadPool, ThreadPoolBuildError, ThreadPoolBuilder, current_num_threads, current_thread_index};

pub mod iter {
    pub struct Par<I>(pub I);

    pub trait ParallelIterator: Sized {
        type Seq: Iterator;
        fn seq(self) -> Self::Seq;
        fn map<R, F: Fn(<Self::Seq as Iterator>::Item) -> R>(self, f: F) -> Par<std::iter::Map<Self::Seq, F>> {
            Par(self.seq().map(f))
        }
        fn filter<F: Fn(&<Self::Seq as Iterator>::Item) -> bool>(self, f: F) -> Par<std::iter::Filter<Self::Seq, F>> {
            Par(self.seq().filter(f))
        }
        fn filter_map<R, F: Fn(<Self::Seq as Iterator>::Item) -> Option<R>>(self, f: F) -> Par<std::iter::FilterMap<Self::Seq, F>> {
            Par(self.seq().filter_map(f))
        }
        fn flat_map_iter<R: IntoIterator, F: Fn(<Self::Seq as Iterator>::Item) -> R>(self, f: F) -> Par<std::iter::FlatMap<Self::Seq, R, F>> {
            Par(self.seq().flat_map(f))
        }
        fn chain<J: ParallelIterator>(self, other: J) -> Par<std::iter::Chain<Self::Seq, J::Seq>>
        where
            J::Seq: Iterator<Item = <Self::Seq as Iterator>::Item>,
        {
            Par(self.seq().chain(other.seq()))
        }
        fn collect<C: FromIterator<<Self::Seq as Iterator>::Item>>(self) -> C {
            self.seq().collect()
        }
        fn for_each<F: Fn(<Self::Seq as Iterator>::Item)>(self, f: F) {
            self.seq().for_each(f)
        }
        fn try_for_each<E, F: Fn(<Self::Seq as Iterator>::Item) -> Result<(), E>>(self, f: F) -> Result<(), E> {
            self.seq().try_for_each(f)
        }
        fn reduce<D: Fn() -> <Self::Seq as Iterator>::Item, F: Fn(<Self::Seq as Iterator>::Item, <Self::Seq as Iterator>::Item) -> <Self::Seq as Iterator>::Item>(
            self,
            identity: D,
            op: F,
        ) -> <Self::Seq as Iterator>::Item {
            self.seq().fold(identity(), op)
        }
        fn sum<S: std::iter::Sum<<Self::Seq as Iterator>::Item>>(self) -> S {
            self.seq().sum()
        }
        fn count(self) -> usize {
            self.seq().count()
        }
        fn max(self) -> Option<<Self::Seq as Iterator>::Item>
        where
            <Self::Seq as Iterator>::Item: Ord,
        {
            self.seq().max()
        }
    }

    pub trait IndexedParallelIterator: ParallelIterator {
        fn zip<J: ParallelIterator>(self, other: J) -> Par<std::iter::Zip<Self::Seq, J::Seq>> {
            Par(self.seq().zip(other.seq()))
        }
        fn enumerate(self) -> Par<std::iter::Enumerate<Self::Seq>> {
            Par(self.seq().enumerate())
        }
        fn with_min_len(self, _n: usize) -> Self {
            self
        }
    }

    impl<I: Iterator> ParallelIterator for Par<I> {
        type Seq = I;
        fn seq(self) -> I {
            self.0
        }
    }
    impl<I: Iterator> IndexedParallelIterator for Par<I> {}

    pub trait IntoParallelRefIterator<'a> {
        type Seq: Iterator;
        fn par_iter(&'a self) -> Par<Self::Seq>;
    }
    impl<'a, T: 'a> IntoParallelRefIterator<'a> for [T] {
        type Seq = std::slice::Iter<'a, T>;
        fn par_iter(&'a self) -> Par<Self::Seq> {
            Par(self.iter())
        }
    }

    pub trait IntoParallelRefMutIterator<'a> {
        type Seq: Iterator;
        fn par_iter_mut(&'a mut self) -> Par<Self::Seq>;
    }
    impl<'a, T: 'a> IntoParallelRefMutIterator<'a> for [T] {
        type Seq = std::slice::IterMut<'a, T>;
        fn par_iter_mut(&'a mut self) -> Par<Self::Seq> {
            Par(self.iter_mut())
        }
    }

    pub trait IntoParallelIterator {
        type Seq: Iterator;
        fn into_par_iter(self) -> Par<Self::Seq>;
    }
    impl<T> IntoParallelIterator for Vec<T> {
        type Seq = std::vec::IntoIter<T>;
        fn into_par_iter(self) -> Par<Self::Seq> {
            Par(self.into_iter())
        }
    }
    impl IntoParallelIterator for std::ops::Range<u64> {
        type Seq = std::ops::Range<u64>;
        fn into_par_iter(self) -> Par<Self::Seq> {
            Par(self)
        }
    }
}

pub mod prelude {
    pub use crate::iter::{IndexedParallelIterator, IntoParallelIterator, IntoParallelRefIterator, IntoParallelRefMutIterator, ParallelIterator};
}
