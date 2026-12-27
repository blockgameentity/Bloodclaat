//! `(0..96).step_by(32)`, all of it written as numbers: the count of the loop has to say its type, as the key schedule
//! of aes needs it.
fn main() {
    let mut keys = [1u64; 104];
    for i in (0..96).step_by(32) {
        keys[i + 8] += i as u64;
        keys[i + 24] *= 3;
    }
    println!("{:?}", keys.iter().sum::<u64>());
    for i in (0..7usize).step_by(3) {
        print!("{i} ");
    }
    println!();
    // Here the count has its type already.
    for i in (1..=11usize).rev().step_by(2) {
        print!("{i} ");
    }
    println!();
}
