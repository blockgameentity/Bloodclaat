//! A `&mut &[u8]` handed on to a function that moves it past what it took, and a derived order over a lent field.
#[derive(Default)]
struct Block {
    bytes: [u8; 3],
    position: usize,
}

impl Block {
    fn fill(&mut self, input: &mut &[u8]) -> Result<(), u8> {
        let remaining = 3usize.checked_sub(self.position).ok_or(1)?;
        let len = std::cmp::min(input.len(), remaining);
        self.bytes[self.position..][..len].copy_from_slice(&input[..len]);
        self.position = self.position.checked_add(len).ok_or(2)?;
        *input = &input[len..];
        Ok(())
    }
}

struct Encoder {
    block: Block,
    seen: Vec<u8>,
}

impl Encoder {
    fn process(&mut self, input: &mut &[u8]) -> Result<(), u8> {
        self.block.fill(input)?;
        if self.block.position == 3 {
            self.seen.extend_from_slice(&self.block.bytes);
            self.block = Default::default();
        }
        Ok(())
    }
    fn encode(&mut self, mut input: &[u8]) -> Result<usize, u8> {
        let mut rounds = 0;
        while !input.is_empty() {
            self.process(&mut input)?;
            rounds += 1;
        }
        Ok(rounds)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Lent<'a, T> {
    tag: u8,
    value: &'a T,
}

fn main() {
    let mut e = Encoder { block: Block::default(), seen: vec![] };
    println!("{:?} {:?}", e.encode(&[1, 2, 3, 4, 5, 6, 7]), e.encode(&[8, 9]));
    println!("{:?} {}", e.seen, e.block.position);
    let (a, b) = (3u16, 4u16);
    let (x, y) = (Lent { tag: 1, value: &b }, Lent { tag: 1, value: &a });
    println!("{:?} {:?} {}", x.cmp(&y), x.max(y), x == y);
}
