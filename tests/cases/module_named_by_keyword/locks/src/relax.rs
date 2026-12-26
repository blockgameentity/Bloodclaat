pub trait Relax {
    fn turns() -> u32;
}

#[derive(Debug, Default)]
pub struct Spin;

impl Relax for Spin {
    fn turns() -> u32 {
        3
    }
}
