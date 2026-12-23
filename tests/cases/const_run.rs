const fn low(x: u32) -> u8 {
    x.to_le_bytes()[0]
}

pub const FIRST: u8 = low(513);
pub const TWICE: u8 = FIRST * 2;

const fn table() -> [u32; 4] {
    let mut t = [0; 4];
    let mut i = 0;
    while i < 4 {
        t[i] = (i * i) as u32;
        i += 1;
    }
    t
}

const TABLE: [u32; 4] = table();

pub fn run() -> String {
    format!("{} {} {}", FIRST, TWICE, TABLE[3])
}
