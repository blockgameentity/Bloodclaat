// Structs of one name in blocks of different functions are told apart by their functions, also
// where one macro writes them all.
trait Named {
    fn name(&self) -> u32;
}

macro_rules! named {
    ($add:expr) => {{
        struct Own(u32);
        impl Named for Own {
            fn name(&self) -> u32 {
                self.0 + $add
            }
        }
        impl Own {
            fn twice(&self) -> u32 {
                self.0 * 2 + $add
            }
        }
        impl std::fmt::Display for Own {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "own {}", self.0)
            }
        }
        impl std::fmt::Debug for Own {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "Own({})", self.0)
            }
        }
        println!("{} {:?}", Own(3), Own(4));
        Own(1).name() + Own(2).twice() * 1000
    }};
}

fn small() -> u32 {
    named!(100)
}

fn large() -> u32 {
    named!(200)
}

fn main() {
    println!("{} {}", small(), large());
}
