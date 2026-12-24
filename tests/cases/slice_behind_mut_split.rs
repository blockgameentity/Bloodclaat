//! A `&mut &[u8]` parameter pointed at a part of what it held, taken apart into locals first.

fn words<'s>(bytes: &mut &'s [u8], seen: &mut u32) -> Option<&'s [u8]> {
    let offset = bytes.iter().copied().position(|b| {
        *seen += 1;
        b != b' '
    });
    let (_, next) = bytes.split_at(offset.unwrap_or(bytes.len()));
    *bytes = next;
    let offset = bytes.iter().copied().position(|b| b == b' ');
    let (word, next) = bytes.split_at(offset.unwrap_or(bytes.len()));
    *bytes = next;
    if word.is_empty() { None } else { Some(word) }
}

fn count(bytes: &mut &[u8]) -> u32 {
    let mut n = 0;
    while n < 3 {
        let byte = if let Some((byte, remainder)) = (*bytes).split_first() {
            *bytes = remainder;
            *byte
        } else {
            break;
        };
        n += u32::from(byte != b' ');
    }
    n
}

pub struct Iter<'s> {
    bytes: &'s [u8],
    seen: u32,
}

impl<'s> Iterator for Iter<'s> {
    type Item = &'s [u8];
    fn next(&mut self) -> Option<&'s [u8]> {
        words(&mut self.bytes, &mut self.seen)
    }
}

fn counted(it: &mut Iter) -> u32 {
    count(&mut it.bytes)
}

pub fn run() -> String {
    let text = b"  one two   three four".to_vec();
    let mut it = Iter { bytes: &text, seen: 0 };
    let first = it.next();
    let n = counted(&mut it);
    let rest: Vec<usize> = it.by_ref().map(|w| w.len()).collect();
    format!("{first:?} {n} {rest:?} {}", it.seen)
}
