//! The distance between two slices of one buffer, taken from their addresses, as x11rb aligns.

#[derive(Debug)]
struct Short;

fn number(remaining: &[u8]) -> Result<(u8, &[u8]), Short> {
    let bytes = remaining.get(..1).ok_or(Short)?;
    Ok((bytes[0], &remaining[1..]))
}

fn list(remaining: &[u8], n: usize) -> Result<(&[u8], &[u8]), Short> {
    if remaining.len() < n {
        return Err(Short);
    }
    Ok(remaining.split_at(n))
}

fn parse(remaining: &[u8]) -> Result<(Vec<u8>, usize, &[u8]), Short> {
    let value = remaining;
    let (n, remaining) = number(remaining)?;
    let (name, remaining) = list(remaining, n as usize)?;
    let name = name.to_vec();
    let offset = remaining.as_ptr() as usize - value.as_ptr() as usize;
    let misalignment = (4 - (offset % 4)) % 4;
    let remaining = remaining.get(misalignment..).ok_or(Short)?;
    let offset = remaining.as_ptr() as usize - value.as_ptr() as usize;
    Ok((name, offset, remaining))
}

fn twice(remaining: &[u8]) -> Result<(usize, usize, usize), Short> {
    let value = remaining;
    let (_, first, remaining) = parse(remaining)?;
    let (_, second, remaining) = parse(remaining)?;
    let end = &remaining[remaining.len()..];
    Ok((first, second, end.as_ptr() as usize - value.as_ptr() as usize))
}

pub fn run() -> String {
    let bytes = vec![2u8, 7, 8, 9, 1, 5, 0, 0, 3, 3];
    let exact = [2u8, 1, 2, 3];
    let words = [1u32, 2, 3];
    let tail = &words[1..];
    let skipped = tail.as_ptr() as usize - words.as_ptr() as usize;
    format!("{:?} {:?} {:?} {:?} {skipped}", twice(&bytes), twice(&exact), parse(&exact), parse(&bytes[4..]))
}
