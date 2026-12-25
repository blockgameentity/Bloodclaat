//! `getrandom` 0.2, and `rand_core`'s `OsRng` over 0.3: every byte asked for is filled from the
//! kernel. What is random is not printed, only what holds of any answer but a chance in 2^60.
//@ gaps-in: rand_core
use rand_core::{OsRng, TryRngCore};

fn zeros(bytes: &[u8]) -> bool {
    bytes.windows(16).any(|w| w.iter().all(|&b| b == 0))
}

fn main() {
    let (mut a, mut b) = ([0u8; 32], [0u8; 32]);
    getrandom::getrandom(&mut a).unwrap();
    getrandom::getrandom(&mut b).expect("the kernel answers");
    println!("{} {} {}", a != b, zeros(&a), zeros(&b));
    // Past 256 bytes the kernel may answer in parts.
    let mut long = vec![0u8; 100_000];
    getrandom::getrandom(&mut long).unwrap();
    println!("{} {}", long.len(), zeros(&long));
    let mut none: [u8; 0] = [];
    println!("{}", getrandom::getrandom(&mut none).is_ok());
    let mut os = OsRng;
    let mut c = [0u8; 40];
    os.try_fill_bytes(&mut c).unwrap();
    println!("{} {}", zeros(&c), os.try_next_u64().unwrap() != os.try_next_u64().unwrap());
    println!("{}", os.try_next_u32().map(|n| n.count_ones() <= 32).unwrap_or(false));
}
