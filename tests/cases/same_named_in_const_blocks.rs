macro_rules! flags {
    ($name:ident, $add:expr) => {
        pub struct $name(pub u32);
        const _: () = {
            struct Inner(u32);
            impl std::fmt::Binary for Inner {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    write!(f, "b{}", self.0 + $add)
                }
            }
            impl std::fmt::Octal for Inner {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    write!(f, "o{}", self.0 + $add)
                }
            }
            impl $name {
                pub fn show(&self) {
                    println!("{:b} {:o}", Inner(self.0), Inner(self.0));
                }
            }
        };
    };
}
mod a {
    flags!(First, 100);
    flags!(Second, 200);
}
mod b {
    flags!(Third, 300);
}
fn main() {
    a::First(1).show();
    a::Second(1).show();
    b::Third(1).show();
}
