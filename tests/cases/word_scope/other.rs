/// The program says `Item` only of `base`'s, in a crate that does not depend on this one, so this
/// `impl` is left out, gap and all.
pub struct Item;

impl std::fmt::Display for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", std::any::TypeId::of::<u32>() == std::any::TypeId::of::<u8>())
    }
}

pub fn used() -> u32 {
    4
}
