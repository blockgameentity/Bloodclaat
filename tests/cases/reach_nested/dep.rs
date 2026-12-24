//! Functions called only from a function declared inside a method, as `lazy_static` calls what
//! initializes its static, in two modules that each have their own `create`.
pub trait Made {
    fn made(&self) -> Vec<u32>;
}

pub mod first {
    pub struct Table;

    impl super::Made for Table {
        fn made(&self) -> Vec<u32> {
            fn outer() -> Vec<u32> {
                fn initialize() -> Vec<u32> {
                    create()
                }
                initialize()
            }
            outer()
        }
    }

    fn create() -> Vec<u32> {
        vec![1, 2]
    }
}

pub mod second {
    pub struct Table;

    impl super::Made for Table {
        fn made(&self) -> Vec<u32> {
            fn outer() -> Vec<u32> {
                create()
            }
            outer()
        }
    }

    fn create() -> Vec<u32> {
        vec![3]
    }
}
