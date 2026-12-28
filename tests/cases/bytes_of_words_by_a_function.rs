// The words of a state written out as bytes: pieces of the output beside what a function given as a
// value makes of each word, `u32::to_be_bytes` or `u64::to_be_bytes`.
use std::num::Wrapping;

#[derive(Clone)]
enum State {
    As64([Wrapping<u64>; 2]),
    As32([Wrapping<u32>; 2]),
}

struct Output([u8; 20]);

fn format_output<T, F, const N: usize>(input: [Wrapping<T>; 2], f: F) -> Output
where
    F: Fn(T) -> [u8; N],
    T: Copy,
{
    let mut output = Output([0; 20]);
    output.0.chunks_mut(N).zip(input.iter().copied().map(|Wrapping(w)| f(w))).for_each(|(o, i)| {
        o.copy_from_slice(&i);
    });
    output
}

impl State {
    fn written(self) -> Output {
        match self {
            Self::As64(state) => format_output::<_, _, { size_of::<u64>() }>(state, u64::to_be_bytes),
            Self::As32(state) => format_output::<_, _, { size_of::<u32>() }>(state, u32::to_be_bytes),
        }
    }
}

fn main() {
    println!("{:?}", State::As32([Wrapping(0x01020304), Wrapping(0xfffefdfc)]).written().0);
    println!("{:?}", State::As64([Wrapping(1), Wrapping(u64::MAX - 1)]).written().0);
}
