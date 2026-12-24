mod helpers {
    pub(crate) fn set_up(x: i32) -> i32 {
        x + 1
    }
    pub(crate) fn set_up_wide(x: i64) -> i64 {
        x + 2
    }
}

pub mod create {
    pub trait With1<T> {
        fn with1(x: T) -> T;
    }
}

pub struct Instruction;

impl create::With1<i32> for Instruction {
    fn with1(x: i32) -> i32 {
        helpers::set_up(x)
    }
}

impl create::With1<i64> for Instruction {
    fn with1(x: i64) -> i64 {
        helpers::set_up_wide(x)
    }
}

pub fn used() -> u32 {
    7
}
