//@ link-args: -lm
//@ blood-panics
// A value from C that no variant of the enum has. Rust leaves that undefined; the translation stops.

#[repr(u32)]
#[derive(Debug, Clone, Copy)]
enum Level {
    Low = 3,
    High = 100,
}

unsafe extern "C" {
    #[link_name = "abs"]
    fn level_abs(x: i32) -> Level;
}

fn main() {
    println!("{:?}", unsafe { level_abs(-3) });
    println!("{:?}", unsafe { level_abs(-100) });
    let _unread = unsafe { level_abs(-4) };
    println!("after");
}
