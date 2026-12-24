pub trait Kind {
    fn kind(&self) -> u32;
}

macro_rules! impl_kind {
    ($($t:ty),*) => {$(
        impl Kind for $t {
            fn kind(&self) -> u32 {
                3
            }
        }
    )*}
}

impl_kind!(std::io::Stdin, std::io::Stdout, std::io::Stderr);
