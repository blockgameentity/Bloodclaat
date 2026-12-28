// A trait's method answers items of a local array of a type parameter as a tuple, as image's `channels4` does.
trait Full: Copy { const MAX: Self; }
impl Full for u8 { const MAX: u8 = 255; }
impl Full for u16 { const MAX: u16 = 65535; }
trait Pixel { type Part: Full; fn four(&self) -> (Self::Part, Self::Part, Self::Part, Self::Part); }
struct Rgb<T>([T; 3]);
struct Luma<T>([T; 1]);
macro_rules! pixel { ($($name:ident $n:literal)*) => { $(impl<T: Full> Pixel for $name<T> {
    type Part = T;
    fn four(&self) -> (T, T, T, T) {
        const CHANNELS: usize = $n;
        let mut channels = [T::MAX; 4];
        channels[0..CHANNELS].copy_from_slice(&self.0);
        (channels[0], channels[1], channels[2], channels[3])
    }
})* } }
pixel!(Rgb 3 Luma 1);

fn main() {
    println!("{:?} {:?}", Rgb([1u8, 2, 3]).four(), Luma([9u16]).four());
}
