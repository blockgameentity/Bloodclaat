// A function of C given as a value to a function of the program that calls it through pointers to
// arrays, as ring gives the block function of a digest that the processor's features choose.
//@ gap-beside: Chunks_4.as_ptr: address of a list's elements
use std::num::{NonZeroUsize, Wrapping};

#[derive(Clone, Copy)]
struct Chunks<'a, T, const N: usize>(&'a [T]);

impl<'a, T, const N: usize> Chunks<'a, T, N> {
    fn as_ptr(&self) -> *const [T; N] {
        self.0.as_ptr().cast()
    }

    fn len(&self) -> usize {
        self.0.len() / N
    }
}

fn chunks<T, const N: usize>(of: &[T]) -> (Chunks<'_, T, N>, &[T]) {
    let (whole, rest) = of.split_at(of.len() / N * N);
    (Chunks(whole), rest)
}

unsafe fn through<U, Cpu, const LEN: usize>(
    state: &mut [Wrapping<U>; 2],
    data: Chunks<u8, LEN>,
    cpu: Cpu,
    f: unsafe extern "C" fn(*mut [Wrapping<U>; 2], *const [u8; LEN], NonZeroUsize),
) {
    if let Some(blocks) = NonZeroUsize::new(data.len()) {
        let data = data.as_ptr();
        let _: Cpu = cpu;
        unsafe { f(state, data, blocks) }
    }
}

fn copied(state: &mut [Wrapping<u32>; 2], data: &[u8], back: bool) -> usize {
    let (whole, rest) = chunks::<u8, 4>(data);
    if back {
        unsafe extern "C" {
            fn memmove(to: *mut [Wrapping<u32>; 2], from: *const [u8; 4], len: NonZeroUsize);
        }
        unsafe { through::<u32, (), 4>(state, whole, (), memmove) }
    } else {
        unsafe extern "C" {
            fn memcpy(to: *mut [Wrapping<u32>; 2], from: *const [u8; 4], len: NonZeroUsize);
        }
        unsafe { through::<u32, bool, 4>(state, whole, true, memcpy) }
    }
    rest.len()
}

fn main() {
    let mut state = [Wrapping(0x01020304u32), Wrapping(5)];
    println!("{} {:x} {}", copied(&mut state, &[9, 8, 7, 6, 5, 4, 3, 2, 1], false), state[0].0, state[1].0);
    println!("{} {:x} {}", copied(&mut state, &[255; 12], true), state[0].0, state[1].0);
    println!("{} {:x} {}", copied(&mut state, &[1, 2], true), state[0].0, state[1].0);
}
