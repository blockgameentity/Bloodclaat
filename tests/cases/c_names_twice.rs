//! Two C functions that have one name in Rust, as `CRYPTO_memcmp` of two libraries: each call reaches its own.
mod upper {
    unsafe extern "C" {
        #[link_name = "\u{1}toupper"]
        pub fn change(c: i32) -> i32;
    }
}

mod lower {
    unsafe extern "C" {
        #[link_name = "tolower"]
        pub fn change(c: i32) -> i32;
    }
}

fn both(f: unsafe extern "C" fn(i32) -> i32, c: i32) -> i32 {
    unsafe { f(c) }
}

fn main() {
    println!("{} {}", unsafe { upper::change(98) }, unsafe { lower::change(66) });
    println!("{} {}", both(upper::change, 99), both(lower::change, 67));
}
