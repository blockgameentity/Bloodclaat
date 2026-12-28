//! A map over a list of its own, whose `get` answers one side of the pair that the list lends, as litemap's `LiteMap::get`.
use std::borrow::Borrow;
use std::cmp::Ordering;
use std::marker::PhantomData;

pub trait Store<K: ?Sized, V: ?Sized> {
    fn lm_len(&self) -> usize;
    fn lm_get(&self, index: usize) -> Option<(&K, &V)>;
    fn lm_binary_search_by<F>(&self, cmp: F) -> Result<usize, usize>
    where
        F: FnMut(&K) -> Ordering;
}

impl<K, V> Store<K, V> for Vec<(K, V)> {
    fn lm_len(&self) -> usize {
        self.len()
    }
    fn lm_get(&self, index: usize) -> Option<(&K, &V)> {
        self.as_slice().get(index).map(|(k, v)| (k, v))
    }
    fn lm_binary_search_by<F>(&self, mut cmp: F) -> Result<usize, usize>
    where
        F: FnMut(&K) -> Ordering,
    {
        self.as_slice().binary_search_by(|(k, _)| cmp(k))
    }
}

pub struct LiteMap<K: ?Sized, V: ?Sized, S = Vec<(K, V)>> {
    pub values: S,
    _key: PhantomData<K>,
    _value: PhantomData<V>,
}

impl<K: ?Sized, V: ?Sized, S> LiteMap<K, V, S>
where
    S: Store<K, V>,
{
    pub fn over(values: S) -> Self {
        LiteMap { values, _key: PhantomData, _value: PhantomData }
    }
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        match self.find_index(key) {
            #[allow(clippy::unwrap_used)]
            Ok(found) => Some(self.values.lm_get(found).unwrap().1),
            Err(_) => None,
        }
    }
    pub fn find_index<Q>(&self, key: &Q) -> Result<usize, usize>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.values.lm_binary_search_by(|k| k.borrow().cmp(key))
    }
}
