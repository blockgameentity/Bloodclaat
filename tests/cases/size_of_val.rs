use std::mem::{align_of_val, size_of_val};

#[repr(C)]
struct Header {
    tag: u8,
    len: u32,
}

fn pick(count: &mut usize) -> usize {
    *count += 1;
    println!("picked {}", *count);
    *count - 1
}

fn measure(words: &[u16], text: &str) -> usize {
    size_of_val(words) + size_of_val(text) + align_of_val(words)
}

fn main() {
    let h = Header { tag: 1, len: 2 };
    println!("{} {}", size_of_val(&h), align_of_val(&h));
    println!("{}", h.tag as u32 + h.len);
    let bits = [0u64; 4];
    println!("{} {}", size_of_val(&bits), 8 * size_of_val(&bits[0]));
    let mut count = 0;
    println!("{}", size_of_val(&bits[pick(&mut count)]));
    println!("{}", measure(&[1, 2, 3], "héllo"));
}
