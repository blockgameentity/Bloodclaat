// A trait that a blanket gives to what has another, asked of a list's items by the impl for lists: der's DerOrd of
// GeneralSubtree, whose list is compared by ValueOrd for Vec<T>.
use std::cmp::Ordering;

pub trait ValueOrd {
    fn value_cmp(&self, other: &Self) -> Ordering;
}

pub trait FixedTag {
    const TAG: u8;
}

pub trait DerOrd {
    fn der_cmp(&self, other: &Self) -> Ordering;
}

impl<T: ValueOrd + FixedTag> DerOrd for T {
    fn der_cmp(&self, other: &Self) -> Ordering {
        T::TAG.cmp(&T::TAG).then_with(|| self.value_cmp(other))
    }
}

impl<T: DerOrd> ValueOrd for Vec<T> {
    fn value_cmp(&self, other: &Self) -> Ordering {
        for (a, b) in self.iter().zip(other.iter()) {
            match a.der_cmp(b) {
                Ordering::Equal => (),
                found => return found,
            }
        }
        self.len().cmp(&other.len())
    }
}

pub struct Subtree {
    pub base: u8,
}

impl ValueOrd for Subtree {
    fn value_cmp(&self, other: &Self) -> Ordering {
        self.base.cmp(&other.base)
    }
}

impl FixedTag for Subtree {
    const TAG: u8 = 48;
}

pub struct ValueRef<'a, T>(pub &'a T);

impl<T: ValueOrd> ValueOrd for ValueRef<'_, T> {
    fn value_cmp(&self, other: &Self) -> Ordering {
        self.0.value_cmp(other.0)
    }
}

pub fn run() -> String {
    let list = |all: &[u8]| all.iter().map(|x| Subtree { base: *x }).collect::<Vec<_>>();
    let (a, b, c) = (list(&[1, 2]), list(&[1, 3]), list(&[1, 2, 0]));
    format!("{:?} {:?} {:?}", ValueRef(&a).value_cmp(&ValueRef(&b)), ValueRef(&c).value_cmp(&ValueRef(&a)), ValueRef(&a).value_cmp(&ValueRef(&a)))
}
