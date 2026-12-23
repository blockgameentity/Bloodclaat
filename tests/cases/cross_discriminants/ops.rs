#[derive(Clone, Copy, PartialEq)]
pub enum Op { Nop = 0, Load = 61, Store = 62 }

#[derive(Debug)]
pub struct Low { pub at: u32 }
