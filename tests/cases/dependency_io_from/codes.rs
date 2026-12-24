//! A dependency's error code, printed as `std::io::Error` prints it, as `rustix`'s `Errno` is.

mod low {
    #[derive(Clone, Copy)]
    pub struct Code(u16);

    impl Code {
        pub const fn new(raw: u32) -> Self {
            Code(raw as u16)
        }

        pub fn raw(self) -> i32 {
            self.0 as i32
        }
    }
}

mod high {
    use std::fmt;

    pub use super::low::Code;

    impl fmt::Display for Code {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            std::io::Error::from(*self).fmt(f)
        }
    }

    impl From<Code> for std::io::Error {
        fn from(code: Code) -> Self {
            Self::from_raw_os_error(code.raw())
        }
    }
}

pub use high::Code;
