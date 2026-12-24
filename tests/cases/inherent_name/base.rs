/// The program calls a `new` of another crate, which cannot be this one: a path in an inherent block
/// names the crate of the type. So this is left out, gap and all.
pub struct Unused;

impl Unused {
    pub fn new() -> bool {
        std::any::type_name::<u8>().len() == 2
    }
}

pub fn made() -> u32 {
    3
}
