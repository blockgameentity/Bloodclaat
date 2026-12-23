#![allow(non_snake_case)]

fn pair(n: u32) -> (u32, u32) {
    (n, n + 1)
}

fn main() {
    let (A, rest) = pair(3);
    let Total = A + rest;
    if let Some(B) = Total.checked_mul(2) {
        println!("{A} {rest} {Total} {B}");
    }
}
