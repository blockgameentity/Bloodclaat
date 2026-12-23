//! An associated constant of a const generic impl that is the parameter itself.
struct Fixed<const SIZE: usize> {
    len: usize,
}

impl<const SIZE: usize> Fixed<SIZE> {
    const SIZE: usize = SIZE;

    fn room(&self) -> usize {
        Self::SIZE - self.len
    }
}

type Wide = Fixed<20>;

fn main() {
    let a: Wide = Fixed { len: 3 };
    let b: Fixed<8> = Fixed { len: 1 };
    println!("{} {} {} {}", a.room(), b.room(), Wide::SIZE, Fixed::<8>::SIZE);
}
