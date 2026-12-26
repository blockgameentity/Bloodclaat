//! subtle's comparisons and choices, which must take as long whatever the values are. The crate is
//! translated as it is written, so what was looked at is its translation: `ct_eq` of lists leaves early
//! on the lengths alone, as in Rust, goes over every item and gathers with `&=`; `conditional_select`,
//! `conditional_assign`, `conditional_swap` and `conditional_negate` mask, with no branch on the choice. So does
//! the machine code of a release build (x86-64): it branches on the lengths and the number of items only, and what
//! `Choice::from` hides stays a value the compiler does not know.
use std::cmp::Ordering;
use subtle::{Choice, ConditionallyNegatable, ConditionallySelectable, ConstantTimeEq, ConstantTimeLess};

/// Its negation is an operator of a reference to it.
#[derive(Clone, Copy, Debug)]
struct Field(i64);

impl<'a> std::ops::Neg for &'a Field {
    type Output = Field;
    fn neg(self) -> Field {
        Field(101 - self.0)
    }
}

impl ConditionallySelectable for Field {
    fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self {
        Field(i64::conditional_select(&a.0, &b.0, choice))
    }
}

/// Has no negation, so no `conditional_negate`.
#[derive(Clone, Copy, Debug)]
struct Limb(u32);

impl ConditionallySelectable for Limb {
    fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self {
        Limb(u32::conditional_select(&a.0, &b.0, choice))
    }
}

struct Mac {
    bytes: Vec<u8>,
}

impl ConstantTimeEq for Mac {
    fn ct_eq(&self, other: &Self) -> Choice {
        self.bytes.ct_eq(&other.bytes)
    }
}

fn main() {
    let held = Mac { bytes: vec![1, 2, 3, 4] };
    for other in [vec![1, 2, 3, 4], vec![1, 2, 3, 5], vec![9, 2, 3, 4], vec![1, 2, 3]] {
        let same: bool = held.ct_eq(&Mac { bytes: other }).into();
        print!("{same} ");
    }
    println!("{}", [7u8; 4].ct_eq(&[7u8; 4]).unwrap_u8());

    let mut n = 5i32;
    n.conditional_negate(Choice::from(0));
    print!("{n} ");
    n.conditional_negate(Choice::from(1));
    println!("{n}");
    let mut f = Field(40);
    f.conditional_negate(Choice::from(1));
    println!("{f:?}");

    let (mut a, mut b) = (3u8, 200u8);
    u8::conditional_swap(&mut a, &mut b, Choice::from(1));
    println!("{a} {b} {}", u64::conditional_select(&1, &u64::MAX, Choice::from(1)));
    let mut l = Limb(8);
    l.conditional_assign(&Limb(9), Choice::from(0));
    print!("{l:?} ");
    l.conditional_assign(&Limb(9), Choice::from(1));
    println!("{:?}", Ordering::conditional_select(&Ordering::Less, &Ordering::Greater, Choice::from(1)));
    println!("{} {}", Ordering::Less.ct_eq(&Ordering::Greater).unwrap_u8(), Ordering::Less.ct_lt(&Ordering::Equal).unwrap_u8());
    println!("{:?}", [1.cmp(&2) as i8, 2.cmp(&1) as i8, 3u8.cmp(&3) as i8]);
    println!("{l:?} {}", 5u32.ct_eq(&6).unwrap_u8());
}
