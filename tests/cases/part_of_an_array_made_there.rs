use std::io::{Cursor, Read};

fn rows(data: &[u8], wide: usize) -> std::io::Result<Vec<Vec<u8>>> {
    let mut from = Cursor::new(data);
    let over = (4 - wide % 4) % 4;
    let pad = &mut [0; 4][..over];
    let mut out = Vec::new();
    while (from.position() as usize) < data.len() {
        let mut row = vec![0u8; wide];
        from.read_exact(&mut row)?;
        from.read_exact(pad)?;
        out.push(row);
    }
    Ok(out)
}

fn sum(n: usize) -> u32 {
    let few = &mut [1u32, 2, 3, 4][..n];
    for x in few.iter_mut() {
        *x *= 10;
    }
    few.iter().sum()
}

pub fn run() -> String {
    let data: Vec<u8> = (1..=16).collect();
    format!("{:?} {:?} {:?} {}", rows(&data, 3).unwrap(), rows(&data, 6).unwrap(), rows(&data[..7], 3).is_err(), sum(3))
}
