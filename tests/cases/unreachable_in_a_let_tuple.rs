// `let (a, b) = match x { .., _ => unreachable!() }` inside an arm with a guard, as fdeflate's
// Decompressor::read_code_lengths.
struct Reader {
    lengths: [u8; 8],
    read: usize,
    bits: u8,
}

impl Reader {
    fn take(&mut self, symbols: &[u8]) -> Result<(), String> {
        for &symbol in symbols {
            match symbol {
                s if s <= 15 => {
                    self.lengths[self.read] = s;
                    self.read += 1;
                }
                16..=18 => {
                    let (base_repeat, extra_bits) = match symbol {
                        16 => (3usize, 2u8),
                        17 => (3, 3),
                        18 => (11, 7),
                        _ => unreachable!(),
                    };
                    if self.bits < extra_bits {
                        return Ok(());
                    }
                    self.read = (self.read + base_repeat).min(7);
                }
                _ => return Err(format!("bad {symbol}")),
            }
        }
        Ok(())
    }
}

fn main() {
    let mut reader = Reader { lengths: [0; 8], read: 0, bits: 3 };
    println!("{:?}", reader.take(&[4, 16, 5, 18, 17]));
    println!("{} {:?}", reader.read, reader.lengths);
    println!("{:?}", reader.take(&[40]));
}
