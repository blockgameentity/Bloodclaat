// A value given by a type or held by one, asked for by value, where what is held has a slice in it.
trait Static<T: Copy>: Copy { fn val(self) -> T; }
#[derive(Copy, Clone)]
struct N2;
impl Static<usize> for N2 { fn val(self) -> usize { 2 } }
#[derive(Copy, Clone)]
struct On;
impl<T: Copy> Static<Option<T>> for On { fn val(self) -> Option<T> { None } }
#[derive(Copy, Clone)]
struct Os<T>(T);
impl<T: Copy> Static<Option<T>> for Os<T> { fn val(self) -> Option<T> { Some(self.0) } }
fn wrap_len<'a, B: Static<usize>, P: Static<Option<u8>>, W: Static<Option<(usize, &'a [u8])>>>(bit: B, pad: P, wrap: W, n: usize) -> usize {
    let n = n * bit.val() + if pad.val().is_some() { 1 } else { 0 };
    match wrap.val() {
        None => n,
        Some((col, end)) => n + end.len() * ((n + col - 1) / col),
    }
}
fn wrapped<'a, W: Static<Option<(usize, &'a [u8])>>>(wrap: W, out: &mut Vec<u8>) {
    let Some((col, end)) = wrap.val() else { return };
    for _ in 0..col { out.extend_from_slice(end); }
    if let Some((_, end)) = wrap.val() { out.push(end[0]); }
}
fn main() {
    let end = b"\r\n".to_vec();
    println!("{} {}", wrap_len(N2, On, On, 7), wrap_len(N2, Os(b'='), Os((4, &end[..])), 7));
    let mut out = Vec::new();
    wrapped(Os((2, &end[..])), &mut out);
    wrapped(On, &mut out);
    println!("{out:?}");
}
