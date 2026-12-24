enum State {
    Start(u8, [u8; 3]),
    Sum(u8, u32),
    Done(u32),
}

struct Parser {
    state: State,
    seen: u32,
}

fn next(data: &[u8], at: &mut usize) -> Result<u8, u32> {
    let byte = data.get(*at).copied().ok_or(*at as u32)?;
    *at += 1;
    Ok(byte)
}

impl Parser {
    /// Each state reads what it can and moves on. Running out keeps what was read so far.
    fn parse(&mut self, data: &[u8], at: &mut usize) -> Result<u32, u32> {
        loop {
            match &mut self.state {
                State::Start(count, buffer) => {
                    while (*count as usize) < buffer.len() {
                        buffer[*count as usize] = next(data, at)?;
                        *count += 1;
                    }
                    let first = buffer[0];
                    let total = buffer[1] as u32 + buffer[2] as u32;
                    self.seen += 1;
                    self.state = State::Sum(first, total);
                }
                State::Sum(left, total) => {
                    while *left > 0 {
                        *total += next(data, at)? as u32;
                        *left -= 1;
                    }
                    if *total > 100 {
                        self.state = State::Done(*total);
                    } else {
                        self.state = State::Start(0, [0; 3]);
                    }
                }
                State::Done(total) => {
                    return Ok(*total);
                }
            }
        }
    }
}

pub fn run() -> String {
    let data: Vec<u8> = vec![2, 3, 4, 5, 6, 1, 90, 20, 7, 9];
    let mut parser = Parser { state: State::Start(0, [0; 3]), seen: 0 };
    let mut out = String::new();
    let mut at = 0;
    for end in 1..=data.len() {
        let answer = parser.parse(&data[..end], &mut at);
        let state = match parser.state {
            State::Start(count, _) => count as u32,
            State::Sum(left, total) => left as u32 * 1000 + total,
            State::Done(total) => total,
        };
        out.push_str(&format!("{answer:?} {state} {}\n", parser.seen));
    }
    out
}
