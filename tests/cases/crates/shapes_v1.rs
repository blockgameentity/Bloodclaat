/// The older build: the same names with other answers.
pub const SIDES: u32 = 3;

#[derive(Clone, Copy)]
pub struct Point {
    pub x: i32,
}

impl Point {
    pub fn scaled(&self) -> i32 {
        self.x * 10
    }
}

pub fn name() -> u32 {
    1
}
