//! The method of the `*const` blanket that only panics is not there to be called: the block that
//! Blood has is that of `*mut`.
//@ gap: call of `keep`, which panics in the blanket for `*const` pointers
struct List;

trait FromOne<P> {
    fn keep(v: Self) -> u32;
}

trait Flat: Copy {
    fn flat(self) -> u32;
}

#[derive(Clone, Copy)]
struct One(u32);

impl Flat for One {
    fn flat(self) -> u32 {
        self.0
    }
}

impl<T: Flat> FromOne<*mut List> for T {
    fn keep(v: T) -> u32 {
        v.flat()
    }
}

impl<T: Flat> FromOne<*const List> for T {
    fn keep(_v: T) -> u32 {
        unimplemented!()
    }
}

fn never(n: u32) -> u32 {
    if n > 100 { <One as FromOne<*const List>>::keep(One(n)) } else { n }
}

pub fn run() -> String {
    format!("{} {}", <One as FromOne<*mut List>>::keep(One(3)), never(5))
}
