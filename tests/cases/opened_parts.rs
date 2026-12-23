fn suffix(dst: &mut [u8], src: &[u8]) -> bool {
    let start = if let Some(start) = dst.len().checked_sub(src.len()) {
        start
    } else {
        return false;
    };
    let dst = if let Some(dst) = dst.get_mut(start..) {
        dst
    } else {
        return false;
    };
    dst.copy_from_slice(src);
    true
}

fn prefix(dst: &mut Vec<u8>, src: &[u8]) -> bool {
    let Some(dst) = dst.get_mut(..src.len()) else { return false };
    dst.copy_from_slice(src);
    true
}

fn matched(dst: &mut Vec<u32>, i: usize) -> u32 {
    let slot = match dst.get_mut(i) {
        Some(slot) => slot,
        None => return 0,
    };
    *slot += 10;
    *slot
}

fn main() {
    let mut a = [0u8; 6];
    println!("{} {:?}", suffix(&mut a, b"ab"), a);
    println!("{}", suffix(&mut a[..1], b"ab"));
    let mut v = vec![0u8; 5];
    println!("{} {:?}", prefix(&mut v, b"xy"), v);
    let mut n = vec![1u32, 2];
    println!("{} {} {:?}", matched(&mut n, 1), matched(&mut n, 5), n);
}
