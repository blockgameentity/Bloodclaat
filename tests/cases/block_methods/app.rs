use base::{Holder, Label, One, Tag};

/// A second trait for the same primitives, from another crate and module.
pub trait Named {
    fn described<T: std::fmt::Display>(&self, with: T) -> String {
        format!("named {}", with)
    }
}

mod here {
    impl super::Named for u8 {}
}

mod there {
    impl super::Named for u32 {}
}

pub fn run() -> String {
    let a: Holder<[u8; 0]> = Holder([]);
    let b = Holder([1u8, 2]);
    let c = Holder(7u32);
    let mut out = format!("{} | {} | {}\n", a.described(1), b.described("two"), c.described(3));
    out += &format!("{} {} {}\n", a.scaled(5u32), b.scaled(5u8), c.scaled(5u16));
    out += &format!("{} | {} {}\n", Label::described(&One, 4), Tag::described(&One, 5), One.scaled(6u32));
    let small = 9u8;
    let size = 11usize;
    out += &format!("{} | {} | {}\n", Label::described(&small, 1), Tag::described(&small, 2), Named::described(&small, 3));
    out += &format!("{} | {}\n", size.described(4), Named::described(&12u32, 5));
    out += &format!("{} {}\n", small.scaled(2u32), size.scaled(2u32));
    out += &format!("{} {}\n", base::Words::all(&a, 1), base::Words::all(&c, 2));
    a.shout();
    b.shout();
    c.shout();
    Label::shout(&One);
    Tag::shout(&One);
    Label::shout(&small);
    Tag::shout(&small);
    size.shout();
    out
}
