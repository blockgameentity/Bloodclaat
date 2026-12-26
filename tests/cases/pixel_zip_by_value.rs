// A closure given an element of each of two lists, the second taken out of its reference by the pattern: image's `apply2`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rgb<T>([T; 3]);

impl<T: Copy> Rgb<T> {
    fn apply2<F>(&mut self, other: &Rgb<T>, mut f: F)
    where
        F: FnMut(T, T) -> T,
    {
        for (a, &b) in self.0.iter_mut().zip(other.0.iter()) {
            *a = f(*a, b)
        }
    }

    fn map2<F>(&self, other: &Self, f: F) -> Self
    where
        F: FnMut(T, T) -> T,
    {
        let mut this = *self;
        this.apply2(other, f);
        this
    }
}

fn main() {
    let a = Rgb([1u8, 2, 3]);
    let b = Rgb([10u8, 20, 30]);
    println!("{:?} {:?}", a.map2(&b, |x, y| x + y), a);
    let c = Rgb([0.5f32, 1.0, 1.5]);
    println!("{:?}", c.map2(&c, |x, y| x * y));
}
