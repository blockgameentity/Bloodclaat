//! A slice of what a type parameter stands for, made from an address and answered, and handed to a generic function.
fn title_buffer<'a, T>(out: *mut T, size: u32) -> &'a mut [T] {
    if out.is_null() {
        return &mut [];
    }
    unsafe { std::slice::from_raw_parts_mut(out, size as usize) }
}

fn copy_truncated<T: Copy + Default>(text: &[T], out: &mut [T]) -> u32 {
    let Some(room) = out.len().checked_sub(1) else {
        return 0;
    };
    let n = text.len().min(room);
    out[..n].copy_from_slice(&text[..n]);
    out[n] = T::default();
    n as u32
}

extern "C" fn name_w(out: *mut u16, size: u32) -> u32 {
    let wide: Vec<u16> = "wide".encode_utf16().collect();
    copy_truncated(&wide, title_buffer(out, size))
}

extern "C" fn name_a(out: *mut u8, size: u32) -> u32 {
    copy_truncated("narrow".as_bytes(), title_buffer(out, size))
}

fn main() {
    let mut w = [9u16; 8];
    println!("{} {w:?}", name_w(w.as_mut_ptr(), 8));
    println!("{} {w:?}", name_w(w.as_mut_ptr(), 3));
    let mut a = [9u8; 8];
    println!("{} {a:?}", name_a(a.as_mut_ptr(), 7));
    println!(
        "{} {}",
        name_a(std::ptr::null_mut(), 7),
        name_w(w.as_mut_ptr(), 0)
    );
    let all = title_buffer(w.as_mut_ptr(), 4);
    all[3] = 77;
    println!("{} {w:?}", all.len());
}
