//! A trait method that answers `&mut self` through an associated type, as anstream's
//! `AsLockedWrite`: a copy would lose what is written through it, so it is a gap.
//@ gap: a `&mut` parameter answered back through a trait
//@ gap: write through a `&mut` held in a struct or answered by a call

trait Locked {
    type Write<'w>
    where
        Self: 'w;
    fn locked(&mut self) -> Self::Write<'_>;
}

impl Locked for Vec<u8> {
    type Write<'w> = &'w mut Vec<u8>;
    fn locked(&mut self) -> Self::Write<'_> {
        self
    }
}

pub fn run() -> String {
    let mut v: Vec<u8> = Vec::new();
    v.locked().push(1);
    format!("{}", v.len())
}
