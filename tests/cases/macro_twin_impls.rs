/// Impl blocks that one macro made alike: only the code each invocation wrote tells their bodies apart.
pub struct X86;
pub struct Arm;

macro_rules! first {
    ($head:literal $(, $rest:literal)*) => {
        $head
    };
}

macro_rules! registers {
    ($arch:ident { $($val:literal = $num:literal),* }) => {
        impl $arch {
            pub const FIRST: u16 = first!($($num),*);
            pub fn name_to_register(value: &str) -> Option<u16> {
                match value {
                    $($val => Some($num),)*
                    _ => None,
                }
            }
        }
    };
}

registers!(X86 {
    "$eax" = 0,
    "ebx" = 3
});

registers!(Arm {
    "x0" = 10,
    "x1" = 11
});

trait Named {
    fn shown() -> String;
    fn sized(n: u32) -> u32;
}

macro_rules! named {
    ($name:literal $ty:ident $by:literal) => {
        impl Named for $ty {
            fn shown() -> String {
                $name.to_string()
            }
            fn sized(n: u32) -> u32 {
                n + $by
            }
        }
    };
}

named!("intel" X86 4);
named!("arm" Arm 8);

fn main() {
    println!("{:?} {:?}", X86::name_to_register("$eax"), Arm::name_to_register("x1"));
    println!("{} {} {} {}", X86::shown(), Arm::shown(), X86::sized(1), Arm::sized(1));
    println!("{} {}", X86::FIRST, Arm::FIRST);
}
