fn step(data: &[u8]) -> (bool, &[u8]) {
    match data.first() {
        Some(&b'.') => (true, &data[1..]),
        _ => (false, data),
    }
}

fn name(data: &[u8]) -> (Option<u8>, &[u8]) {
    match data.first() {
        Some(&b) if b != b':' => (Some(b), &data[1..]),
        _ => (None, data),
    }
}

fn parts(data: &[u8]) -> (Vec<(bool, u8)>, &[u8]) {
    let mut data = data;
    let mut result = Vec::new();
    loop {
        let (dot, remaining) = step(data);
        match name(remaining) {
            (Some(byte), remaining) => {
                data = remaining;
                result.push((dot, byte));
            }
            _ => break,
        }
    }
    (result, data)
}

fn lines(data: &[u8], out: &mut Vec<Vec<(bool, u8)>>) {
    let mut data = data;
    while let Some(&first) = data.first() {
        match first {
            b'\n' => data = &data[1..],
            b'#' => data = &data[1..],
            _ => {
                let (found, remaining) = parts(data);
                data = if remaining.is_empty() { remaining } else { &remaining[1..] };
                out.push(found);
            }
        }
    }
}

fn main() {
    let mut out = Vec::new();
    lines(b".a.bc:\n#d:e.f", &mut out);
    for found in &out {
        println!("{found:?}");
    }
}
