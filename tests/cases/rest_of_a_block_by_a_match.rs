// The rest of a block that a `match` takes apart and then chooses: what is left after a byte is set, or,
// where that is too short, the whole block again after it was used. As ring pads the end of a digest.
struct Sums {
    sum: u64,
    blocks: usize,
}

impl Sums {
    fn take(&mut self, block: &[u8]) -> usize {
        for b in block { self.sum = self.sum.wrapping_mul(31).wrapping_add(*b as u64) }
        self.blocks += 1;
        block.len()
    }

    fn finish(mut self, block: &mut [u8; 16], pending: usize, len: usize) -> Result<(u64, usize), Option<usize>> {
        let block = &mut block[..len];
        let padding = match block.get_mut(pending..) {
            Some([separator, padding @ ..]) => {
                *separator = 0x80;
                padding
            }
            unreachable => return Err(unreachable.as_deref().map(|r| r.len())),
        };
        let padding = match padding.len().checked_sub(4) {
            Some(_) => padding,
            None => {
                padding.fill(0);
                let _ = self.take(block);
                &mut block[..]
            }
        };
        let (to_zero, tail) = padding.split_at_mut(padding.len() - 2);
        to_zero.fill(0);
        tail.copy_from_slice(&(pending as u16).to_be_bytes());
        let _ = self.take(block);
        Ok((self.sum, self.blocks))
    }
}

fn main() {
    for (pending, len) in [(0, 8), (3, 8), (4, 8), (7, 8), (8, 8), (9, 8), (11, 16), (12, 16)] {
        let mut block = [7u8; 16];
        println!("{pending} {len}: {:?} {block:?}", Sums { sum: 1, blocks: 0 }.finish(&mut block, pending, len));
    }
}
