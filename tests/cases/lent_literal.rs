fn fill(buf: &mut [u8]) -> usize {
    for (i, b) in buf.iter_mut().enumerate() {
        *b = i as u8;
    }
    buf.len()
}

struct Code(u8);

impl Code {
    fn write(&self, buf: &mut [u8]) -> u8 {
        buf[0] = self.0;
        buf[0]
    }
}

pub fn run() -> String {
    format!("{} {} {}", fill(&mut [0; 36]), fill(&mut [1, 2, 3]), Code(7).write(&mut [0u8; 4]))
}
