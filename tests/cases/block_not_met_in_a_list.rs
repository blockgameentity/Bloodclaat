// An impl over a type's parameter is for no list whose items lack what the impl for lists asks of them:
// der's ValueOrd for EncodeValueRef<Vec<GeneralSubtree>>, of items that are encoded and have no order.
use std::cmp::Ordering;

pub trait Encode {
    fn len(&self) -> usize;
}

pub trait ValueOrd {
    fn value_cmp(&self, other: &Self) -> Ordering;
}

pub trait DerOrd {
    fn der_cmp(&self, other: &Self) -> Ordering;
}

impl<T: Encode + ValueOrd> DerOrd for T {
    fn der_cmp(&self, other: &Self) -> Ordering {
        self.len()
            .cmp(&other.len())
            .then_with(|| self.value_cmp(other))
    }
}

impl<T: Encode> Encode for Vec<T> {
    fn len(&self) -> usize {
        self.iter().map(|x| x.len()).sum()
    }
}

impl<T: DerOrd> ValueOrd for Vec<T> {
    fn value_cmp(&self, other: &Self) -> Ordering {
        for (a, b) in self.iter().zip(other) {
            let by = a.der_cmp(b);
            if by != Ordering::Equal {
                return by;
            }
        }
        self.as_slice().len().cmp(&other.as_slice().len())
    }
}

pub struct Lent<'a, T>(pub &'a T);

impl<T: Encode> Encode for Lent<'_, T> {
    fn len(&self) -> usize {
        self.0.len() + 1
    }
}

impl<T: ValueOrd> ValueOrd for Lent<'_, T> {
    fn value_cmp(&self, other: &Self) -> Ordering {
        self.0.value_cmp(other.0)
    }
}

pub struct Name(pub String);

impl Encode for Name {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl ValueOrd for Name {
    fn value_cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

pub struct Subtree(pub u32);

impl Encode for Subtree {
    fn len(&self) -> usize {
        self.0 as usize
    }
}

pub fn run() -> String {
    let names = |all: &[&str]| all.iter().map(|x| Name(x.to_string())).collect::<Vec<_>>();
    let (a, b, c) = (names(&["ab", "c"]), names(&["ab", "d"]), names(&["ab"]));
    let trees = vec![Subtree(3), Subtree(4)];
    format!(
        "{:?} {:?} {:?} {:?} {} {}",
        Lent(&a).der_cmp(&Lent(&b)),
        Lent(&a).der_cmp(&Lent(&c)),
        Lent(&c).value_cmp(&Lent(&a)),
        Lent(&a).value_cmp(&Lent(&a)),
        Lent(&trees).len(),
        Lent(&c).len()
    )
}
