//! `array::from_fn` and `array.map`, with effects whose order shows.
pub fn run() -> String {
    let mut out = String::new();
    let mut calls = Vec::new();
    let squares: [u64; 6] = std::array::from_fn(|i| {
        calls.push(i as u64);
        (i * i) as u64
    });
    out.push_str(&format!("{squares:?} {calls:?}\n"));
    let doubled = squares.map(|x| x * 2);
    out.push_str(&format!("{doubled:?}\n"));
    let big: [u32; 100] = std::array::from_fn(|i| i as u32 * 3);
    out.push_str(&format!("{} {}\n", big[99], big.len()));
    let names = [1u64, 2, 3].map(|x| format!("n{x}"));
    out.push_str(&format!("{names:?}\n"));
    let lengths = names.map(|s| s.len() as u64);
    out.push_str(&format!("{lengths:?}\n"));
    out
}
