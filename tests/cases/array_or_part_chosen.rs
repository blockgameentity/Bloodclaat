// One of several arrays of a struct, of different lengths, chosen by a `match` as one slice, as miniz_oxide picks the code
// sizes a table is made from: it is read while other fields are written.
struct Table {
    fast: [i16; 8],
    used: u16,
}
struct Sizes {
    kind: u8,
    literal: [u8; 12],
    dist: [u8; 6],
    code: [u8; 4],
    lengths: [u16; 3],
    tables: [Table; 3],
}
fn new(kind: u8) -> Sizes {
    Sizes {
        kind,
        literal: [1, 2, 3, 1, 2, 3, 1, 2, 3, 0, 0, 9],
        dist: [4, 4, 1, 0, 2, 7],
        code: [5, 6, 5, 6],
        lengths: [11, 5, 4],
        tables: [const { Table { fast: [0; 8], used: 0 } }; 3],
    }
}
fn init(r: &mut Sizes, next: &mut usize) -> Option<u32> {
    loop {
        let at = r.kind as usize;
        let sizes = match at {
            0 => &mut r.literal[..],
            1 => &mut r.dist,
            2 => &mut r.code,
            _ => return None,
        };
        let table = &mut r.tables[at];
        table.fast.fill(-1);
        let length = r.lengths[at] as usize;
        if length > sizes.len() {
            return None;
        }
        let mut total = 0;
        for &size in &sizes[..length] {
            if size as usize >= table.fast.len() {
                return None;
            }
            table.fast[size as usize] += 1;
            table.used += 1;
            total += u32::from(size);
        }
        for n in 0..length {
            total += u32::from(sizes[n]) * n as u32;
        }
        if r.kind == 0 {
            *next += total as usize;
            return Some(total);
        }
        r.kind -= 1;
        *next += 1;
    }
}
fn main() {
    for kind in 0..4 {
        let mut r = new(kind);
        let mut next = 0;
        println!("{:?} {next}", init(&mut r, &mut next));
        for table in &r.tables {
            println!("{:?} {}", table.fast, table.used);
        }
    }
}
