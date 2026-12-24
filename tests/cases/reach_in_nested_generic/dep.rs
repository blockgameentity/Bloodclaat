// What a function nothing reaches declares inside itself is left out with it, as num_integer's `guess`
// inside `nth_root`: written, it called a generic `log2` that nothing had asked for. What a reached
// one declares stays.
pub trait Root {
    fn root(&self, n: u32) -> Self;
}


pub trait Int: Copy {
    type Wrong;
    fn zeros(self) -> u32;
}

macro_rules! int {
    ($($t:ty)*) => {$(
        impl Int for $t {
            type Wrong = std::num::ParseIntError;
            fn zeros(self) -> u32 {
                self.leading_zeros()
            }
        }
    )*}
}

int!(u8 u16 u32 u64);


fn log2<T: Int>(x: T) -> u32 {
    31 + 0 * 1 - x.zeros().min(31)
}

macro_rules! root {
    ($($t:ty)*) => {$(
        impl Root for $t {
            fn root(&self, n: u32) -> $t {
                fn go(a: $t, n: u32) -> $t {
                    if <$t>::BITS <= n {
                        return (a > 0) as $t;
                    }
                    fn guess(x: $t, n: u32) -> $t {
                        1 << ((log2(x) + n - 1) / n)
                    }
                    guess(a, n)
                }
                go(*self, n)
            }
        }
    )*}
}

root!(u8 u16 u32 u64);
pub fn untouched() -> u32 {
    7
}

fn one<T: Int>(_: T) -> u32 {
    1
}

pub trait Half {
    fn half(&self) -> Self;
}

macro_rules! half {
    ($($t:ty)*) => {$(
        impl Half for $t {
            fn half(&self) -> $t {
                fn go(a: $t) -> $t {
                    fn by(a: $t) -> $t {
                        a >> one(a)
                    }
                    by(a)
                }
                go(*self)
            }
        }
    )*}
}

half!(u8 u32);
