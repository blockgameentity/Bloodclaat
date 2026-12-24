//! Passes the crate on, as `wayland_backend` does: its types are then printed through this one.
pub use smallvec;

pub enum Arg {
    Number(u32),
    Owned(Loud),
}

pub struct Loud(pub u64);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop arg {}", self.0);
    }
}

pub struct Message {
    pub opcode: u16,
    pub args: smallvec::SmallVec<[Arg; 4]>,
}
