// What `bitflags!` writes: a public struct whose field is a type of its own `const _` block.
trait Raw {
    type Internal;
}

macro_rules! flags {
    ($name:ident) => {
        pub struct $name(<$name as Raw>::Internal);

        const _: () = {
            #[derive(Clone, Copy)]
            pub struct Inner(u32);

            impl Raw for $name {
                type Internal = Inner;
            }

            impl $name {
                pub fn of(bits: u32) -> Self {
                    Self(Inner(bits))
                }
                pub fn bits(&self) -> u32 {
                    self.0 .0
                }
            }
        };
    };
}

mod m {
    use super::Raw;
    flags!(Caps);
    flags!(Kinds);
    flags!(Modes);
}

fn main() {
    println!("{} {} {}", m::Caps::of(1).bits(), m::Kinds::of(2).bits(), m::Modes::of(3).bits());
}
