//! A function declared in a method whose parameter has the bound of the method's own, `impl Visit<Size = u32>`,
//! once written out and once by a macro, as the ciphers of aes call theirs behind a check of the processor.
trait Visit {
    type Size;
    fn call(self, with: &mut Backend) -> Self::Size;
}

struct Backend {
    calls: u32,
}

struct Add(u32);

impl Visit for Add {
    type Size = u32;
    fn call(self, with: &mut Backend) -> u32 {
        with.calls += self.0;
        with.calls
    }
}

struct Name(String);

impl Visit for Name {
    type Size = u32;
    fn call(self, with: &mut Backend) -> u32 {
        with.calls += 1;
        println!("named {} at {}", self.0, with.calls);
        self.0.len() as u32
    }
}

struct Plain {
    fast: bool,
}

impl Plain {
    fn run(&self, back: &mut Backend, f: impl Visit<Size = u32>) -> u32 {
        if self.fast {
            fn inner(back: &mut Backend, f: impl Visit<Size = u32>) -> u32 {
                f.call(back) + 100
            }
            inner(back, f)
        } else {
            f.call(back)
        }
    }

    fn named<V: Visit<Size = u32>>(&self, back: &mut Backend, f: V) -> u32 {
        fn inner<V: Visit<Size = u32>>(back: &mut Backend, f: V) -> u32 {
            f.call(back) + 1000
        }
        inner(back, f)
    }
}

macro_rules! cipher {
    ($name:ident, $by:expr) => {
        struct $name {
            fast: bool,
        }

        impl $name {
            fn run(&self, back: &mut Backend, f: impl Visit<Size = u32>) -> u32 {
                if self.fast {
                    #[inline]
                    fn inner(
                        back: &mut Backend,
                        f: impl Visit<Size = u32>,
                    ) -> u32 {
                        f.call(back) * $by
                    }
                    inner(back, f)
                } else {
                    f.call(back)
                }
            }
        }
    };
}

cipher!(Twice, 2);
cipher!(Thrice, 3);

fn main() {
    let mut back = Backend { calls: 0 };
    for fast in [true, false] {
        println!("{}", Plain { fast }.run(&mut back, Add(3)));
        println!("{}", Plain { fast }.named(&mut back, Name("four".to_string())));
        println!("{}", Twice { fast }.run(&mut back, Name("abc".to_string())));
        println!("{}", Thrice { fast }.run(&mut back, Add(1)));
    }
    println!("{}", back.calls);
}
