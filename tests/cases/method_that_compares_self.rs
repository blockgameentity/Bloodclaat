// A trait's own method that asks `PartialEq` of `Self`, taken by an `impl` for a generic type, as `One::is_one` of
// num_traits for `Wrapping<T>`; and a function that changes the items it is given a walk of, called with a slice,
// as num_bigint's `twos_complement`.
use std::num::Wrapping;

trait One: Sized {
    fn one() -> Self;
    fn is_one(&self) -> bool
    where
        Self: PartialEq,
    {
        *self == Self::one()
    }
}

impl One for u8 {
    fn one() -> u8 {
        1
    }
}

impl<T: One> One for Wrapping<T> {
    fn one() -> Self {
        Wrapping(T::one())
    }
}

#[derive(Clone, PartialEq, Debug)]
struct Pair<A, B>(A, B);

impl<A: One, B: One> One for Pair<A, B> {
    fn one() -> Self {
        Pair(A::one(), B::one())
    }
}

fn complement<'a, I>(digits: I)
where
    I: IntoIterator<Item = &'a mut u8>,
{
    let mut carry = true;
    for d in digits {
        *d = !*d;
        if carry {
            *d = d.wrapping_add(1);
            carry = *d == 0;
        }
    }
}

fn complement_le(digits: &mut [u8]) {
    complement(digits)
}

fn main() {
    println!("{} {}", Wrapping(1u8).is_one(), Wrapping(3u8).is_one());
    println!("{} {}", Pair(1u8, Wrapping(1u8)).is_one(), Pair(2u8, 1u8).is_one());
    println!("{:?}", Pair::<u8, u8>::one());
    let mut digits = vec![0u8, 0, 5, 1];
    complement_le(&mut digits);
    println!("{:?}", digits);
    complement_le(&mut digits[1..]);
    complement(&mut digits);
    let mut two = [1u8, 2];
    complement(two.iter_mut());
    println!("{:?} {:?}", digits, two);
}
