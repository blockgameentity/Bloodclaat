// A method whose body one macro hands to another, which writes the `impl`, as `bitflags!` does.
// The macro that hands the body over is above the one with the `impl`, so none is above the body.
macro_rules! forward {
    ($name:ident) => {
        methods! {
            $name,
            raw(self) {
                self.0
            }
        }
    };
}

macro_rules! methods {
    ($on:ty, $name:ident($this:ident) $body:block) => {
        impl $on {
            pub fn $name(&$this) -> u32 $body
        }
    };
}

trait Raw {
    type Internal;
}

pub struct Caps(<Caps as Raw>::Internal);

const _: () = {
    #[derive(Clone, Copy)]
    pub struct Inner(u32);

    impl Raw for Caps {
        type Internal = Inner;
    }

    forward!(Inner);

    impl Caps {
        pub fn of(bits: u32) -> Self {
            Self(Inner(bits))
        }
        pub fn bits(&self) -> u32 {
            self.0.raw()
        }
    }
};

fn main() {
    println!("{}", Caps::of(5).bits());
}
