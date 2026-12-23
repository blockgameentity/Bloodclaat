#[derive(Clone, Copy)]
pub enum Code {
    Zero,
    Five = 5,
    Six,
    Minus = -3,
    After,
}

#[derive(Clone, Copy)]
pub enum Plain {
    A,
    B,
}

pub const SIX: i64 = Code::Six as i64;
pub const WRAPPED: i32 = -128i8 as i32;

pub struct Counter {
    pub n: u64,
}

impl Counter {
    pub fn step(&self) -> u64 {
        const STEP: u64 = 4;
        fn add(a: u64) -> u64 {
            a + STEP
        }
        add(self.n)
    }
}

fn nums(c: Code) -> String {
    format!("{} {} {}", c as i32, c as u8, c as u64)
}

pub fn run() -> String {
    const K: u64 = 3;
    fn twice(a: u64) -> u64 {
        fn once(a: u64) -> u64 {
            a + K
        }
        once(once(a))
    }
    let filled: [u8; const { 1 + 2 }] = [7; 3];
    let block = const { K * 10 };
    let five = Code::Five as u32;
    let b = Plain::B as usize + Plain::A as usize;
    let c = Counter { n: 1 };
    format!(
        "{} {} {} {} {} {SIX} {WRAPPED} {five} {b} {} {} {block} {}",
        nums(Code::Zero),
        nums(Code::Six),
        nums(Code::Minus),
        nums(Code::After),
        Code::After as i8,
        twice(1),
        filled.len(),
        c.step(),
    )
}
