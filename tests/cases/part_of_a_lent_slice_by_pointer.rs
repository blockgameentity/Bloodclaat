// Functions that answer a part of the slice they were given, through its pointer, and what works on such parts in turn.
fn chunk<T>(x: &[T], n: usize, i: usize) -> &[T] {
    assert!((i + 1) * n <= x.len());
    unsafe { core::slice::from_raw_parts(x.as_ptr().add(n * i), n) }
}
fn chunk_mut<T>(x: &mut [T], n: usize, i: usize) -> &mut [T] {
    assert!((i + 1) * n <= x.len());
    unsafe { core::slice::from_raw_parts_mut(x.as_mut_ptr().add(n * i), n) }
}
fn first(x: &mut [u32], n: usize) -> &mut [u32] {
    assert!(n <= x.len());
    unsafe { core::slice::from_raw_parts_mut(x.as_mut_ptr(), n) }
}
fn turns<F: FnMut(usize)>(n: usize, mut f: F) { for i in 0..n { f(i); } }
fn double(input: &[u8], output: &mut [u8]) {
    for (o, i) in output.iter_mut().zip(input) { *o = i.wrapping_mul(2); }
}
fn all(input: &[u8], output: &mut [u8]) {
    let n = input.len() / 3;
    turns(n, |i| {
        let input = chunk(input, 3, i);
        let output = chunk_mut(output, 3, n - 1 - i);
        double(input, output);
    });
    double(&input[3 * n..], &mut output[3 * n..]);
}
trait Size: Copy { fn val(self) -> usize; }
#[derive(Clone, Copy)]
struct Two;
impl Size for Two { fn val(self) -> usize { 2 } }
#[derive(Clone, Copy)]
struct Three;
impl Size for Three { fn val(self) -> usize { 3 } }
fn one<B: Size>(bit: B, input: &[u8], output: &mut [u8]) -> Result<(), usize> {
    for j in 0..input.len() { if input[j] == 0 { return Err(j); } output[j] = input[j] * bit.val() as u8; }
    Ok(())
}
fn sized<B: Size>(bit: B, input: &[u8], output: &mut [u8]) -> Result<(), usize> {
    debug_assert_eq!(input.len(), output.len());
    let k = bit.val();
    let n = input.len() / k;
    for i in 0..n {
        let input = chunk(input, k, i);
        let output = chunk_mut(output, k, i);
        one(bit, input, output).map_err(|e| k * i + e)?;
    }
    one(bit, &input[k * n..], &mut output[k * n..]).map_err(|e| k * n + e)
}
fn checked(input: &[u8], output: &mut [u8]) -> Result<(), usize> {
    for i in 0..input.len() / 2 {
        let input = chunk(input, 2, i);
        let output = chunk_mut(output, 2, i);
        if input[1] == 0 { return Err(2 * i); }
        output[0] = input[1];
        output[1] = input[0];
    }
    Ok(())
}
fn main() {
    let input = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let mut out = [0u8; 8];
    all(&input, &mut out);
    println!("{out:?}");
    println!("{:?} {out:?}", checked(&input, &mut out));
    println!("{:?} {out:?}", checked(&[9, 8, 7, 0], &mut out));
    println!("{:?} {out:?}", sized(Two, &input, &mut out));
    println!("{:?} {out:?}", sized(Three, &[1, 1, 1, 1, 0, 1, 1, 1], &mut out));
    let mut words = vec![1u32, 2, 3];
    first(&mut words, 2)[1] = 9;
    for w in first(&mut words, 3).iter_mut() { *w += 1; }
    println!("{words:?} {:?}", chunk(&["a", "b", "c", "d"], 2, 1));
}
