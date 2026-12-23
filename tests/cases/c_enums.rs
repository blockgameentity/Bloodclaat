//@ link-args: -lm
// Enums without fields passed to C and returned by it as the integer their `repr` makes them.

#[repr(u32)]
#[derive(Debug, Clone, Copy)]
enum Level {
    Low = 3,
    High = 100,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
enum Sign {
    Minus = -5,
    Plus = 7,
}

unsafe extern "C" {
    #[link_name = "abs"]
    fn level_abs(x: Level) -> Level;
    #[link_name = "abs"]
    fn magnitude(x: Sign) -> i32;
}

fn main() {
    for level in [Level::Low, Level::High] {
        let back = unsafe { level_abs(level) };
        println!("{:?} {}", back, back as u32);
    }
    for sign in [Sign::Minus, Sign::Plus] {
        println!("{:?} {}", sign, unsafe { magnitude(sign) });
    }
    let through: unsafe extern "C" fn(Level) -> Level = level_abs;
    println!("{:?}", unsafe { through(Level::High) });
}
