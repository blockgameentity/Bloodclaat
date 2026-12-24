// C functions called from spawned threads, as a driver thread asks the system about devices.

use std::thread;

unsafe extern "C" {
    fn abs(x: i32) -> i32;
    fn toupper(c: i32) -> i32;
}

fn loud(c: u8) -> char {
    unsafe { toupper(c as i32) as u8 as char }
}

fn main() {
    let other = thread::spawn(|| (unsafe { abs(-7) }, loud(b'a')));
    println!("{:?}", other.join().unwrap());
    println!("{} {}", unsafe { abs(-9) }, loud(b'z'));
}
