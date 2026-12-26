// Text kept in an array beside its length and read through a raw slice of the array, as jiff's `ArrayStr`:
// what holds one derives `Debug`, which reads it.
use std::fmt;

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub struct ArrayText<const N: usize> {
    len: u8,
    bytes: [u8; N],
}

impl<const N: usize> ArrayText<N> {
    pub fn new(s: &str) -> Option<ArrayText<N>> {
        if s.len() > N {
            return None;
        }
        let mut bytes = [0; N];
        bytes[..s.len()].copy_from_slice(s.as_bytes());
        Some(ArrayText { len: s.len() as u8, bytes })
    }

    pub fn as_str(&self) -> &str {
        // SAFETY: the first `len` bytes were a `str`.
        unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(self.bytes.as_ptr(), self.len as usize)) }
    }
}

impl<const N: usize> std::ops::Deref for ArrayText<N> {
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl<const N: usize> fmt::Debug for ArrayText<N> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

#[derive(Debug, Clone)]
pub struct Header {
    version: ArrayText<5>,
    zones: Vec<ArrayText<30>>,
}

fn sum(values: &[u32; 4], n: usize) -> u32 {
    let part: &[u32] = unsafe { std::slice::from_raw_parts(values.as_ptr(), n) };
    part.iter().sum()
}

fn main() {
    let header = Header {
        version: ArrayText::new("2025a").unwrap(),
        zones: ["Europe/Copenhagen", "", "Åland"].iter().filter_map(|s| ArrayText::new(s)).collect(),
    };
    println!("{header:?}");
    println!("{} {} {}", header.version.as_str(), header.zones[0].as_str().len(), header.zones[2].as_str().starts_with('Å'));
    println!("{:?} {}", ArrayText::<3>::new("four"), header.zones[1] < header.zones[0]);
    println!("{} {}", sum(&[1, 2, 3, 4], 3), sum(&[1, 2, 3, 4], 0));
}
