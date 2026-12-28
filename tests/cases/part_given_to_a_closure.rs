// A part of the bytes a function is given goes to a closure in a struct around it, beside a state that the
// closure changes too, and the rest of the bytes is worked on after, as ring opens a message block by block.
struct Overlapping<'a, T> {
    in_out: &'a mut [T],
    src: usize,
}

struct State {
    sum: u64,
    key: [u8; 3],
}

impl<'a, T> Overlapping<'a, T> {
    fn new(in_out: &'a mut [T], src: usize) -> Result<Self, usize> {
        if src <= in_out.len() { Ok(Self { in_out, src }) } else { Err(src) }
    }

    fn len(&self) -> usize {
        self.in_out[self.src..].len()
    }
}

fn open_whole_partial(
    key: [u8; 3],
    in_out: &mut [u8],
    start: u64,
    open_whole: impl FnOnce(&[u8; 3], &mut State, Overlapping<u8>, &mut u64),
) -> Result<(u64, u64), usize> {
    let mut count = start;
    let mut state = State { sum: 0, key };
    let end = in_out.len() - in_out.len() % 4;
    let whole = Overlapping::new(&mut in_out[..end], 0)?;
    let whole_len = whole.len();
    open_whole(&key, &mut state, whole, &mut count);
    let rest = Overlapping::new(&mut in_out[whole_len..], 0)?;
    for b in rest.in_out.iter_mut() { *b = 0 }
    Ok((state.sum + state.key.len() as u64, count))
}

fn opened(state: &mut State, part: Overlapping<u8>, count: &mut u64) {
    for (k, b) in part.in_out.iter_mut().enumerate() {
        state.sum += *b as u64;
        *b ^= state.key[k % state.key.len()];
        *count += 1;
    }
}

fn main() {
    let mut message: Vec<u8> = (1..=10).collect();
    println!("{:?}", open_whole_partial([1, 2, 3], &mut message, 5, |_, state, part, count| opened(state, part, count)));
    println!("{message:?}");
    println!("{:?}", open_whole_partial([9, 9, 9], &mut message[..3], 0, |_, state, part, count| opened(state, part, count)));
    println!("{message:?}");
}
