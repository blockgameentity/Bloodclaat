struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn two(&mut self) -> [u8; 2] {
        let (head, rest) = self.0.split_at(2);
        self.0 = rest;
        head.try_into().unwrap_or([0; 2])
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.two())
    }
}

fn sum(data: &[u8]) -> u32 {
    let mut r = Reader(data);
    let mut n = 0;
    while r.0.len() >= 2 {
        n = n * 7 + r.u16() as u32;
    }
    n + r.0.len() as u32
}

fn main() {
    let data: Vec<u8> = (1..=9).collect();
    println!("{} {}", sum(&data), sum(&data[3..]));
}
