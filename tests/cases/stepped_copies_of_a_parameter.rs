// A stepped iterator over the copied items of a slice of a type parameter: idna's Decoder::decode<T: Unit + Copy>.
pub trait Unit {
    fn digit(&self) -> Option<u32>;
}

impl Unit for u8 {
    fn digit(&self) -> Option<u32> {
        (*self as char).to_digit(36)
    }
}

impl Unit for char {
    fn digit(&self) -> Option<u32> {
        self.to_digit(36)
    }
}

fn sum<T: Unit + Copy>(input: &[T]) -> Result<Vec<u32>, usize> {
    let base = input.len() / 2;
    let mut out = Vec::new();
    let mut iter = input[base..].iter().copied();
    loop {
        let mut total = 0;
        let mut turns = 0;
        loop {
            let Some(unit) = iter.next() else {
                if turns > 0 {
                    out.push(total);
                }
                return Ok(out);
            };
            total += unit.digit().ok_or(out.len())?;
            turns += 1;
            if turns == 2 {
                break;
            }
        }
        out.push(total);
    }
}

pub fn run() -> String {
    let chars: Vec<char> = "xyz9a!".chars().collect();
    let none: Vec<u8> = Vec::new();
    format!("{:?} {:?} {:?} {:?}", sum(b"abc123"), sum(&chars), sum(&none), sum(&['1', '2']))
}
