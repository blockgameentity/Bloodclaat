// The vector types have their registers' size and alignment.
use std::arch::x86_64::{__m128i, __m256i};

struct Group(__m128i);

impl Group {
    const WIDTH: usize = std::mem::size_of::<Self>();
}

fn main() {
    println!("{} {} {}", Group::WIDTH, std::mem::align_of::<Group>(), std::mem::size_of::<__m256i>());
}
