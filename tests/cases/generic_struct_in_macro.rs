// Structs with type parameters that a macro declares in each function it writes, as serde_core's
// tuple visitors: nothing but the function around them says their `impl`s' parameters.

trait Visit {
    fn visit(self) -> u64;
}

macro_rules! gather {
    ($name:ident, $($t:ident),+) => {
        fn $name<$($t: Default),+>() -> u64 {
            struct Gather<$($t),+> {
                made: ($($t,)+),
            }
            impl<$($t),+> Visit for Gather<$($t),+> {
                fn visit(self) -> u64 {
                    let _ = self.made;
                    2
                }
            }
            let g = Gather { made: ($($t::default(),)+) };
            g.visit()
        }
    };
}

gather!(two, A, B);

fn main() {
    println!("{}", two::<u8, u16>() + 1);
}
