//! A trait of the program for `PhantomData`, which holds for any type it names, as der's `DerOrd`.
use std::cmp::Ordering;
use std::marker::PhantomData;

trait DerOrd { fn der_cmp(&self, other: &Self) -> Result<Ordering, String>; }

impl<T> DerOrd for PhantomData<T> { fn der_cmp(&self, _other: &Self) -> Result<Ordering, String> { Ok(Ordering::Equal) } }
impl DerOrd for u32 { fn der_cmp(&self, other: &Self) -> Result<Ordering, String> { Ok(self.cmp(other)) } }

struct Serial<P> { inner: u32, profile: PhantomData<P> }

impl<P> DerOrd for Serial<P> {
    fn der_cmp(&self, other: &Self) -> Result<Ordering, String> {
        match self.inner.der_cmp(&other.inner)? { Ordering::Equal => self.profile.der_cmp(&other.profile), o => Ok(o) }
    }
}

pub fn run() -> String {
    let (one, two) = (Serial::<u8> { inner: 1, profile: PhantomData }, Serial::<u8> { inner: 2, profile: PhantomData });
    format!("{:?} {:?}", one.der_cmp(&two), one.der_cmp(&one))
}
