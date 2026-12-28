// `*Self::pick(&[..][..2])`: a function lends out of a list made in the call, and the value is copied out of what it
// lends, as image's pixels are made of their channels. One impl prints, so the methods are not all of one kind.
trait Small: Copy {
    fn num(self) -> i64;
}

impl Small for i32 {
    fn num(self) -> i64 {
        self as i64
    }
}

impl Small for u8 {
    fn num(self) -> i64 {
        self as i64
    }
}

trait Pixel: Copy {
    type Part: Copy;
    fn of(a: Self::Part, b: Self::Part) -> Self;
    fn pick(list: &[Self]) -> &Self;
    fn total(&self) -> i64;
}

#[derive(Clone, Copy, Debug)]
struct Two<T>([T; 2]);

#[derive(Clone, Copy, Debug)]
struct Loud<T> {
    part: T,
}

impl<T: Small> Pixel for Two<T> {
    type Part = T;

    fn of(a: T, b: T) -> Two<T> {
        const LAST: usize = 2;
        *<Two<T> as Pixel>::pick(&[Two([a, a]), Two([b, a]), Two([b, b])][..LAST])
    }

    fn pick(list: &[Self]) -> &Self {
        &list[list.len() - 1]
    }

    fn total(&self) -> i64 {
        self.0[0].num() * 10 + self.0[1].num()
    }
}

impl<T: Small> Pixel for Loud<T> {
    type Part = T;

    fn of(a: T, b: T) -> Loud<T> {
        println!("made");
        *Self::pick(&[Loud { part: a }, Loud { part: b }])
    }

    fn pick(list: &[Self]) -> &Self {
        println!("one of {}", list.len());
        &list[0]
    }

    fn total(&self) -> i64 {
        self.part.num()
    }
}

fn twice<P: Pixel>(a: P::Part, b: P::Part) -> i64 {
    let first = P::of(a, b);
    let second = *P::pick(&[P::of(b, a), first]);
    first.total() * 1000 + second.total()
}

fn main() {
    let made = Two::of(3i32, 4i32);
    let copy = made;
    println!("{made:?} {}", copy.total());
    println!("{} {}", twice::<Two<i32>>(1, 2), twice::<Loud<u8>>(5, 6));
}
