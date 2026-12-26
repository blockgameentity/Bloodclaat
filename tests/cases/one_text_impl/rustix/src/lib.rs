//! A path argument as rustix has it: one trait over every kind of text, whose impls each write a
//! generic method, and a type of its own that asks the trait of the text it holds.

pub mod path {
    pub mod arg {
        pub trait Arg {
            fn length(&self) -> usize;

            fn into_length<T, F: FnOnce(usize) -> T>(self, then: F) -> T
            where
                Self: Sized;
        }

        macro_rules! text {
            ($($on:ty),*) => {$(
                impl Arg for $on {
                    fn length(&self) -> usize {
                        self.len()
                    }

                    fn into_length<T, F: FnOnce(usize) -> T>(self, then: F) -> T {
                        then(self.len())
                    }
                }
            )*};
        }

        text!(&str, &String, String);

        impl Arg for &std::ffi::OsStr {
            fn length(&self) -> usize {
                self.len()
            }

            fn into_length<T, F: FnOnce(usize) -> T>(self, then: F) -> T {
                then(self.len())
            }
        }

        impl Arg for std::ffi::OsString {
            fn length(&self) -> usize {
                self.len()
            }

            fn into_length<T, F: FnOnce(usize) -> T>(self, then: F) -> T {
                then(self.len())
            }
        }

        pub struct Component(pub String);

        impl Arg for Component {
            fn length(&self) -> usize {
                self.0.as_str().length()
            }

            fn into_length<T, F: FnOnce(usize) -> T>(self, then: F) -> T {
                std::ffi::OsStr::new(&self.0).into_length(then)
            }
        }
    }
}

pub fn measured<P: path::arg::Arg>(path: P) -> usize {
    path.length()
}

pub fn asked<P: path::arg::Arg>(path: P, more: usize) -> usize {
    path.into_length(|n| n + more)
}
