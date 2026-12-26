// Constants past a thousand as the length of an array and as a const argument, in a field, a parameter and an answer:
// rustdoc writes their value with an underscore.
mod sizes {
    pub const BLOCK: usize = 4096;
    pub const HIGH: u32 = 999_999;
}

use sizes::{BLOCK, HIGH};

const PAGES: usize = 1_048_576 / BLOCK;
const LINE: usize = 1500;

struct Below<const MAX: u32>(u32);

struct Page {
    bytes: [u8; BLOCK],
    top: Below<{ HIGH }>,
}

fn fill(line: &mut [u8; LINE]) -> usize {
    line[LINE - 1] = 7;
    line.len()
}

fn page(first: u8) -> [u8; BLOCK] {
    let mut bytes = [0; BLOCK];
    bytes[0] = first;
    bytes[BLOCK - 1] = first + 1;
    bytes
}

impl<const MAX: u32> Below<MAX> {
    fn left(&self) -> u32 {
        MAX - self.0
    }
}

fn main() {
    let held = Page { bytes: page(3), top: Below(9) };
    println!("{} {} {}", held.bytes.len(), held.bytes[4095], held.top.left());
    let mut line = [0; LINE];
    println!("{} {} {}", fill(&mut line), line[1499], PAGES);
}
