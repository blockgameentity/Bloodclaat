// A function lends its `&mut [u8]` first to the closure it is given and then to another function, as base64's `encode_helper`.
fn tail(input: &[u8], output: &mut [u8], from: usize, mut to: usize) -> usize {
    for b in &input[from..] { output[to] = b ^ 0x20; to += 1; }
    to
}
fn helper(input: &[u8], output: &mut [u8], prefix: impl FnOnce(&[u8], &mut [u8]) -> (usize, usize)) -> usize {
    let (read, written) = prefix(input, output);
    tail(input, output, read, written)
}

fn main() {
    let mut out = [0u8; 8];
    println!("{} {:?}", helper(b"abcd", &mut out, |_, _| (0, 0)), out);
    println!("{} {:?}", helper(b"wxyz", &mut out, |i, o| { o[0] = i[0]; o[1] = b'.'; (1, 2) }), out);
}
