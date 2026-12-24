//! Nothing of the program depends on this crate, so none of it is translated, gaps and all, though
//! the program says the words its `impl` waits for.
pub struct Name;

impl std::fmt::Display for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", std::any::TypeId::of::<base::Thing>())
    }
}

pub fn untranslatable() -> bool {
    std::any::TypeId::of::<u32>() == std::any::TypeId::of::<u8>()
}
