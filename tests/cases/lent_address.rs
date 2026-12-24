//! A struct keeps the address of a list it was lent, and reads it after the list's last visible
//! use and after other memory has been taken: freed too early, it would read what came after.
struct Stream {
    at: *const u8,
    len: usize,
}

impl Stream {
    fn new(data: &[u8]) -> Stream {
        Stream { at: data.as_ptr(), len: data.len() }
    }

    fn sum(&self) -> u32 {
        let mut total = 0;
        for i in 0..self.len {
            total += unsafe { *self.at.add(i) } as u32;
        }
        total
    }
}

struct Input {
    packed: Vec<u8>,
}

impl Input {
    fn stream(&self, from: usize) -> Stream {
        Stream::new(&self.packed[from..])
    }
}

/// Lends what it was lent.
fn onward(data: &[u8]) -> Stream {
    Stream::new(data)
}

fn filler() -> u32 {
    let junk: Vec<u8> = vec![255; 64];
    junk.iter().map(|b| *b as u32).sum()
}

pub fn run() -> String {
    let mut out = String::new();
    let data: Vec<u8> = (0..64).collect();
    let whole = Stream::new(&data);
    let n = filler();
    out.push_str(&format!("{} {n}\n", whole.sum()));
    let part = onward(&data[60..]);
    let n = filler();
    out.push_str(&format!("{} {n}\n", part.sum()));
    let input = Input { packed: (1..65).collect() };
    let later = input.stream(32);
    let n = filler();
    out.push_str(&format!("{} {n}\n", later.sum()));
    let fixed: [u8; 3] = [7, 8, 9];
    let small = Stream::new(&fixed);
    let n = filler();
    out.push_str(&format!("{} {n}\n", small.sum()));
    out
}
