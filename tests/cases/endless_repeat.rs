struct Rule { words: Vec<u32>, from: usize, to: usize }
const NOP: u32 = 99;
fn apply(code: &mut Vec<u8>, rules: &[Rule]) {
    for rule in rules {
        let words = rule.words.iter().copied().chain(std::iter::repeat(NOP));
        for (at, word) in (rule.from..rule.to).step_by(4).zip(words) {
            code[at..at + 4].copy_from_slice(&word.to_le_bytes());
        }
    }
}
fn padded(name: &str) -> Vec<String> {
    std::iter::repeat(name.to_string()).take(3).collect()
}
fn name_of(n: u8) -> String { format!("n{n}") }
fn main() {
    let mut code = vec![0u8; 16];
    apply(&mut code, &[Rule { words: vec![1, 2], from: 0, to: 16 }]);
    println!("{code:?}");
    println!("{:?}", padded("a"));
    for (i, c) in std::iter::repeat('x').enumerate() {
        if i > 2 { break; }
        println!("{i} {c}");
    }
    let v: Vec<u8> = [1u8, 2].into_iter().chain(std::iter::repeat(0)).take(5).collect();
    println!("{v:?}");
    for line in std::iter::repeat_n(vec![name_of(1)], 2) { println!("{line:?}"); }
    let pairs: Vec<(u8, u8)> = [1u8, 2].iter().copied().zip(std::iter::repeat(7u8)).collect();
    println!("{pairs:?}");
}
