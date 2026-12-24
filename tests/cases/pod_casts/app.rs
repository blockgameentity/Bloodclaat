// `cast_slice` and `bytes_of` as the program uses them: words to bytes and back, rows of words to
// words, floats and a struct of the program's pushed as bytes.
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};

#[repr(C)]
#[derive(Clone, Copy)]
struct Push {
    scale: f32,
    size: [u32; 2],
    offset: i32,
    half: [u16; 2],
}

unsafe impl Zeroable for Push {}
unsafe impl Pod for Push {}

fn copied(words: &[u32]) -> Vec<u8> {
    let mut out = vec![0u8; words.len() * 4];
    out.copy_from_slice(cast_slice(words));
    out
}

fn main() {
    let words = vec![0x0403_0201u32, 0xfffe_fdfc];
    println!("{:?}", copied(&words));
    let bytes: &[u8] = cast_slice(&words);
    let back: &[u32] = cast_slice(bytes);
    println!("{back:?} {}", bytes.len());
    let rows = [[1u32, 2, 3], [4, 5, 6]];
    let flat: &[u32] = cast_slice(&rows);
    println!("{flat:?}");
    let floats = [1.5f32, -2.0];
    let raw: &[u32] = cast_slice(&floats);
    println!("{raw:?}");
    let again: &[f32] = cast_slice(raw);
    println!("{again:?}");
    let push = Push { scale: 0.5, size: [640, 480], offset: -3, half: [7, 0x8000] };
    let out = bytes_of(&push);
    println!("{out:?} {}", out.len());
    let signed: &[i32] = cast_slice(&words);
    println!("{signed:?}");
}
