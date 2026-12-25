// `ref mut` into an enum variant whose struct holds a `&mut` slice, written only through the slice,
// as miniz_oxide's flush_output_buffer: the bytes must reach the caller's buffer.
struct Buf<'a> {
    out: &'a mut [u8],
    size: usize,
}

enum Sink<'a> {
    Buf(Buf<'a>),
    Count(usize),
}

struct Callback<'a> {
    out: Sink<'a>,
}

fn flush(c: &mut Callback, data: &[u8], at: &mut usize) -> usize {
    let mut used = 0;
    if let Sink::Buf(ref mut b) = c.out {
        let n = data.len().min(b.out.len() - *at);
        if n != 0 {
            b.out[*at..*at + n].copy_from_slice(&data[..n]);
        }
        *at += n;
        used = b.size;
    }
    used
}

fn main() {
    let mut bytes = [0u8; 6];
    let mut at = 0;
    let mut sink = Callback { out: Sink::Buf(Buf { out: &mut bytes, size: 7 }) };
    let a = flush(&mut sink, &[1, 2, 3], &mut at);
    let b = flush(&mut sink, &[4, 5], &mut at);
    println!("{a} {b} {at} {bytes:?}");
}
