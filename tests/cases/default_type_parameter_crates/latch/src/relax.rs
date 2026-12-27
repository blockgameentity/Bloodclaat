pub trait Relax {
    fn relax() -> u32;
}
pub struct Spin;
impl Relax for Spin {
    fn relax() -> u32 {
        1
    }
}
pub struct Yield;
impl Relax for Yield {
    fn relax() -> u32 {
        2
    }
}
