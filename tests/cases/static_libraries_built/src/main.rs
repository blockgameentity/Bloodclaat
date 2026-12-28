//@ file-has: package.blood lib_dirs: ["native"], libs: ["left_core", "right_core", "m"]
// Two crates whose build scripts each make a static library, both with a function `mix`: the package
// holds the two libraries, and each call goes to its own.
fn main() {
    println!("{} {}", left::mixed(0x8000_0001, 7), right::mixed(0x8000_0001, 7));
    println!("{}", right::length_of(&[3.0, 4.0, 12.0]));
}
