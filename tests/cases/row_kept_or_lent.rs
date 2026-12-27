enum Prev {
    None,
    From(usize),
    Kept(Vec<u8>),
}

impl Prev {
    fn as_slice<'a>(&'a self, buf: &'a [u8]) -> &'a [u8] {
        match self {
            Prev::None => &[],
            Prev::From(at) => &buf[*at..],
            Prev::Kept(row) => row.as_slice(),
        }
    }
}

pub fn run() -> String {
    let buf = [1u8, 2, 3, 4];
    let all = [Prev::None, Prev::From(2), Prev::Kept(vec![9, 8])];
    let mut out = String::new();
    for p in &all {
        let row = p.as_slice(&buf);
        out.push_str(&format!("{:?} {} ", row, row.len()));
    }
    out
}
