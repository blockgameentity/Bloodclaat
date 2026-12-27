// `try_from` of 128-bit integers into smaller ones, at the edges of each range.
fn show<T: std::fmt::Display, E: std::fmt::Debug>(r: Result<T, E>) -> String {
    match r {
        Ok(v) => format!("{v}"),
        Err(e) => format!("{e:?}"),
    }
}

// A conversion that fails, multiplied on the spot.
fn index_len(n: usize, width: u32) -> Option<u32> {
    let bytes = u32::try_from(n).ok()?.checked_mul(width)?;
    bytes.checked_add(4)
}

fn main() {
    println!("{:?} {:?} {:?}", index_len(5, 2), index_len(1 << 33, 2), index_len(1 << 31, 2));
    for x in [0u128, 255, 256, u64::MAX as u128, u64::MAX as u128 + 1, i64::MAX as u128 + 1, u128::MAX] {
        println!("{x}: {} {} {}", show(u64::try_from(x)), show(i64::try_from(x)), show(u8::try_from(x)));
    }
    for x in [0i128, -1, 127, 128, -128, -129, i64::MAX as i128, i64::MIN as i128, i64::MIN as i128 - 1, u64::MAX as i128, u64::MAX as i128 + 1, i128::MIN] {
        println!("{x}: {} {} {}", show(u64::try_from(x)), show(i64::try_from(x)), show(i8::try_from(x)));
    }
}
