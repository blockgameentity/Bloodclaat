// A local declared before it is assigned, of a struct without `Default`, and a jump out of a loop that has a value.
#[derive(Debug)]
struct Inner {
    at: usize,
    name: &'static str,
}

struct Cursor<'a> {
    bytes: &'a [u8],
    inner: Inner,
    kinds: [u8; 3],
    kind: Kind,
}

#[derive(Debug, Clone, Copy)]
enum Kind {
    Short,
    Long(u32),
}

fn cursor(bytes: &[u8], long: bool) -> usize {
    let c;
    if long {
        c = Cursor { bytes, inner: Inner { at: 2, name: "long" }, kinds: [1, 2, 3], kind: Kind::Long(7) };
    } else {
        c = Cursor { bytes, inner: Inner { at: 1, name: "short" }, kinds: [4, 5, 6], kind: Kind::Short };
    }
    println!("{:?} {:?} {:?}", c.inner, c.kinds, c.kind);
    c.bytes.len() + c.inner.at
}

fn search(rows: &[&[u32]], wanted: u32) -> u32 {
    let mut seen = 0;
    let answer = 'all: loop {
        for (n, row) in rows.iter().enumerate() {
            let last = 'row: loop {
                let mut i = 0;
                while i < row.len() {
                    if row[i] == wanted {
                        break 'all 1000 + n as u32;
                    }
                    if row[i] == 0 {
                        break 'row i as u32;
                    }
                    i += 1;
                }
                break 99;
            };
            seen = seen * 100 + last;
        }
        break seen;
    };
    answer
}

fn modes(steps: &[u8]) -> (u32, u32) {
    let mut total = 0;
    let mut rounds = 0;
    let end = 'outer: loop {
        rounds += 1;
        let step = loop {
            match steps.get(total as usize) {
                None => break 'outer 1,
                Some(0) => break 'outer 2,
                Some(&n) => break n,
            }
        };
        total += 1;
        if step > 5 {
            break 3;
        }
    };
    (end * 100 + total, rounds)
}

fn main() {
    println!("{} {}", cursor(b"abc", true), cursor(b"de", false));
    println!("{}", search(&[&[1, 2], &[3, 0], &[5]], 5));
    println!("{}", search(&[&[1, 2], &[3, 0], &[5]], 8));
    println!("{:?} {:?} {:?}", modes(&[1, 2]), modes(&[1, 0, 2]), modes(&[1, 9, 2]));
}
