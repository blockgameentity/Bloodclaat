//! A generic method called on a `&mut` of a type, where the trait has an impl for `&mut A` that only
//! hands on, as serde's `SeqAccess`.

trait Seq {
    fn next_seed<T: Default + Into<u32>>(&mut self, seed: T) -> Option<(u8, T)>;

    fn next<T: Default + Into<u32>>(&mut self) -> Option<(u8, T)> {
        self.next_seed(T::default())
    }
}

impl<A: Seq + ?Sized> Seq for &mut A {
    fn next_seed<T: Default + Into<u32>>(&mut self, seed: T) -> Option<(u8, T)> {
        (**self).next_seed(seed)
    }
}

struct Count(u8);

impl Seq for Count {
    fn next_seed<T: Default + Into<u32>>(&mut self, seed: T) -> Option<(u8, T)> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some((self.0, seed))
    }
}

fn visit<A: Seq>(mut seq: A) -> u32 {
    let mut total = 0;
    while let Some((n, seed)) = seq.next::<u8>() {
        total += u32::from(n) + u32::from(seed);
    }
    total
}

pub fn run() -> String {
    let mut count = Count(4);
    let lent = visit(&mut count);
    format!("{lent} {} {}", count.0, visit(Count(3)))
}
