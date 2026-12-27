// Bytes copied by address into a `&mut [u8]` that was made a part of itself: base64ct's decode_in_place.
pub fn shift(mut buf: &mut [u8], keep: usize) -> Option<&[u8]> {
    if keep > buf.len() {
        return None;
    }
    buf = &mut buf[..keep];
    let from = buf.len() / 2;
    let rest = buf.len() - from;
    let mut tmp = [0u8; 4];
    if rest > tmp.len() {
        return None;
    }
    tmp[..rest].copy_from_slice(&buf[from..]);
    unsafe {
        std::ptr::copy_nonoverlapping(tmp.as_ptr(), buf.as_mut_ptr(), rest);
        std::ptr::copy_nonoverlapping(tmp.as_ptr(), buf.as_mut_ptr().add(from), rest);
    }
    Some(&buf[..rest])
}

pub fn run() -> String {
    let mut buf = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let short = shift(&mut buf, 5).map(|x| x.to_vec());
    let after = buf;
    let whole = shift(&mut buf, 8).map(|x| x.to_vec());
    let over = shift(&mut buf, 9).is_some();
    format!("{:?} {:?} {:?} {:?} {:?}", short, after, whole, buf, over)
}
