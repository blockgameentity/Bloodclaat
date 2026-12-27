// A `&mut &[u8]` that a method hands on to one that moves it, as base64ct's Encoder::process_buffer: the
// method is copied for each length, by the crate that asks for it, which has no body of the other.
#[derive(Clone, Default, Debug)]
pub struct Block {
    bytes: [u8; 3],
    at: usize,
}

impl Block {
    fn fill(&mut self, input: &mut &[u8]) -> Result<(), String> {
        let left = 3usize.checked_sub(self.at).ok_or("over")?;
        let len = left.min(input.len());
        self.bytes[self.at..][..len].copy_from_slice(&input[..len]);
        self.at += len;
        *input = &input[len..];
        Ok(())
    }

    fn take(&mut self) -> [u8; 3] {
        let bytes = self.bytes;
        *self = Block::default();
        bytes
    }
}

pub struct Encoder<const N: usize> {
    pub rows: Vec<[u8; N]>,
    pub block: Block,
}

impl<const N: usize> Encoder<N> {
    pub fn new() -> Self {
        Encoder { rows: Vec::new(), block: Block::default() }
    }

    pub fn encode(&mut self, mut input: &[u8]) -> Result<usize, String> {
        let mut rounds = 0;
        while !input.is_empty() {
            self.process(&mut input)?;
            rounds += 1;
        }
        Ok(rounds)
    }

    fn process(&mut self, input: &mut &[u8]) -> Result<(), String> {
        self.block.fill(input)?;
        if self.block.at == 3 {
            let block = self.block.take();
            let mut row = [0u8; N];
            for (i, b) in row.iter_mut().enumerate() {
                *b = block[i % 3];
            }
            self.rows.push(row);
        }
        Ok(())
    }
}
