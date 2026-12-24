//! The older version, which the program knows by another name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub wide: u32,
}

impl Size {
    pub fn area(&self) -> u32 {
        self.wide
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Dropped(pub u8);

pub fn unit() -> Size {
    Size { wide: 1 }
}
