use std::fmt::Write;

enum State {
    Extra(u32, u32),
    Zos { offset: u32, end: u32, name: String },
    Done,
}

fn step(s: &mut State) -> u32 {
    match s {
        State::Extra(crc, count) => {
            *crc += *count;
            *count += 1;
            *crc
        }
        State::Zos { offset, end, name } => {
            if *offset >= *end {
                return 0;
            }
            *offset += 2;
            name.push('x');
            *offset + name.len() as u32
        }
        State::Done => 9,
    }
}

fn part(s: &mut State) -> u32 {
    if let State::Zos { ref mut end, offset, .. } = *s {
        *end += offset;
        return *end;
    }
    1
}

pub fn run() -> String {
    let mut out = String::new();
    let mut all = [State::Extra(1, 2), State::Zos { offset: 0, end: 3, name: "n".to_string() }, State::Done];
    for s in all.iter_mut() {
        writeln!(out, "{} {} {} {} {}", step(s), step(s), step(s), part(s), step(s)).unwrap();
    }
    out
}
