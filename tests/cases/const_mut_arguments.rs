//! A trait implemented once for `*const` and once for `*mut` of one type as its argument, as glib's
//! containers from slices. Blood has one pointer type, so the two blocks must not clash.
struct List {
    n: u32,
}

trait FromOne<P> {
    fn give(v: Self) -> u32;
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
    fn give(v: T) -> u32 {
        v.flat() + 1
    }
    fn keep(v: T) -> u32 {
        v.flat() + 2
    }
}

fn same<V>(v: V) -> V {
    v
}

impl<T: Flat> FromOne<*const List> for T {
    fn give(v: T) -> u32 {
        <T as FromOne<*mut List>>::give(same(v))
    }
    fn keep(_v: T) -> u32 {
        unimplemented!()
    }
}

pub fn run() -> String {
    let a = <One as FromOne<*mut List>>::give(One(3));
    let b = <One as FromOne<*const List>>::give(One(5));
    let c = <One as FromOne<*mut List>>::keep(One(7));
    let l = List { n: 9 };
    format!("{a} {b} {c} {}", l.n)
}
