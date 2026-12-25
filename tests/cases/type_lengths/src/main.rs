// A length that a type parameter says: each type given has its own copy, where it is a number.
use generic_array::typenum::{U4, U8, Unsigned};
use generic_array::{ArrayLength, GenericArray};

fn width<N: Unsigned>() -> usize {
    N::USIZE
}

fn zeros<N: ArrayLength<u8>>() -> GenericArray<u8, N> {
    GenericArray::default()
}

struct Buf<N: ArrayLength<u8>> {
    data: GenericArray<u8, N>,
    used: usize,
}

impl<N: ArrayLength<u8>> Buf<N> {
    fn new() -> Self {
        Buf { data: GenericArray::default(), used: 0 }
    }
    fn size(&self) -> usize {
        N::USIZE
    }
    fn push(&mut self, b: u8) {
        if self.used < N::USIZE {
            self.data[self.used] = b;
            self.used += 1;
        }
    }
}

fn main() {
    println!("{} {}", width::<U4>(), width::<U8>());
    println!("{:?}", zeros::<U4>().as_slice());
    let mut short: Buf<U4> = Buf::new();
    let mut long: Buf<U8> = Buf::new();
    for b in 1..7 {
        short.push(b);
        long.push(b);
    }
    println!("{} {:?}", short.size(), short.data.as_slice());
    println!("{} {:?}", long.size(), long.data.as_slice());
}
