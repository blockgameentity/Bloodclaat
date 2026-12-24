//! A stand-in for the crate of the same name, which is mapped: only rustc reads this.
use std::ops::{Deref, DerefMut};

pub trait Array {
    type Item;
    fn size() -> usize;
}

impl<T, const N: usize> Array for [T; N] {
    type Item = T;
    fn size() -> usize {
        N
    }
}

pub struct SmallVec<A: Array>(Vec<A::Item>);
pub struct IntoIter<A: Array>(std::vec::IntoIter<A::Item>);

impl<A: Array> SmallVec<A> {
    pub fn new() -> Self {
        SmallVec(Vec::new())
    }
    pub fn from_vec(v: Vec<A::Item>) -> Self {
        SmallVec(v)
    }
    pub fn into_vec(self) -> Vec<A::Item> {
        self.0
    }
    pub fn inline_size(&self) -> usize {
        A::size()
    }
    pub fn push(&mut self, x: A::Item) {
        self.0.push(x)
    }
    pub fn pop(&mut self) -> Option<A::Item> {
        self.0.pop()
    }
    pub fn insert(&mut self, at: usize, x: A::Item) {
        self.0.insert(at, x)
    }
    pub fn remove(&mut self, at: usize) -> A::Item {
        self.0.remove(at)
    }
    pub fn swap_remove(&mut self, at: usize) -> A::Item {
        self.0.swap_remove(at)
    }
    pub fn truncate(&mut self, n: usize) {
        self.0.truncate(n)
    }
    pub fn clear(&mut self) {
        self.0.clear()
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&mut A::Item) -> bool) {
        self.0.retain_mut(|x| keep(x))
    }
    pub fn from_slice(s: &[A::Item]) -> Self
    where
        A::Item: Copy,
    {
        SmallVec(s.to_vec())
    }
    pub fn extend_from_slice(&mut self, s: &[A::Item])
    where
        A::Item: Copy,
    {
        self.0.extend_from_slice(s)
    }
}

impl<A: Array> Deref for SmallVec<A> {
    type Target = [A::Item];
    fn deref(&self) -> &[A::Item] {
        &self.0
    }
}

impl<A: Array> DerefMut for SmallVec<A> {
    fn deref_mut(&mut self) -> &mut [A::Item] {
        &mut self.0
    }
}

impl<A: Array> Extend<A::Item> for SmallVec<A> {
    fn extend<I: IntoIterator<Item = A::Item>>(&mut self, items: I) {
        self.0.extend(items)
    }
}

impl<A: Array> FromIterator<A::Item> for SmallVec<A> {
    fn from_iter<I: IntoIterator<Item = A::Item>>(items: I) -> Self {
        SmallVec(items.into_iter().collect())
    }
}

impl<A: Array> IntoIterator for SmallVec<A> {
    type Item = A::Item;
    type IntoIter = IntoIter<A>;
    fn into_iter(self) -> IntoIter<A> {
        IntoIter(self.0.into_iter())
    }
}

impl<A: Array> Iterator for IntoIter<A> {
    type Item = A::Item;
    fn next(&mut self) -> Option<A::Item> {
        self.0.next()
    }
}

impl<A: Array> std::fmt::Debug for SmallVec<A>
where
    A::Item: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl<A: Array> PartialEq for SmallVec<A>
where
    A::Item: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<A: Array> Clone for SmallVec<A>
where
    A::Item: Clone,
{
    fn clone(&self) -> Self {
        SmallVec(self.0.clone())
    }
}

#[macro_export]
macro_rules! smallvec {
    () => { $crate::SmallVec::new() };
    ($($x:expr),+) => {{
        let count = [$(stringify!($x)),+].len();
        let mut vec = $crate::SmallVec::new();
        if count <= vec.inline_size() {
            $(vec.push($x);)+
            vec
        } else {
            $crate::SmallVec::from_vec(vec![$($x),+])
        }
    }};
}
