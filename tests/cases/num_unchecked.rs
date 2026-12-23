//! `to_int_unchecked` on values that fit.
fn main() {
    let xs = [0.0f64, 1.9, -1.9, 127.5, -0.5, 2147483647.0];
    for x in xs {
        unsafe {
            let a: i64 = x.to_int_unchecked();
            println!("{a} {}", (x as f32 / 2.0).to_int_unchecked::<i32>());
        }
    }
    unsafe {
        println!("{} {}", 255.9f64.to_int_unchecked::<u8>(), (-128.9f64).to_int_unchecked::<i8>());
        println!("{}", (-0.9f32).to_int_unchecked::<u32>());
    }
}
