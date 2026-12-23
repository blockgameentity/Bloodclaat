struct Serializer<'a> {
    flags: u32,
    w: &'a mut Vec<u8>,
}

impl Serializer<'_> {
    fn serialize(&mut self, n: u32) {
        for i in 0..n {
            self.w.push(b'a' + i as u8);
        }
        match self.w.last() {
            Some(b' ') => {}
            _ => self.w.push(b' '),
        }
        if self.flags > 0 {
            self.w.extend(b"end");
        }
    }
}

struct Stats<'a> {
    total: &'a mut u64,
    out: &'a mut String,
    lines: u32,
}

impl<'a> Stats<'a> {
    fn new(total: &'a mut u64, out: &'a mut String) -> Self {
        Stats { total, out, lines: 0 }
    }

    fn add(&mut self, x: u64) {
        *self.total += x;
        self.out.push_str("+");
        self.lines += 1;
    }
}

fn run(out: &mut Vec<u8>) {
    let mut s = Serializer { flags: 1, w: out };
    s.serialize(3);
}

fn feed(stats: &mut Stats<'_>) {
    stats.add(5);
}

fn some(out: &mut Vec<u8>, stop: u32) -> u32 {
    let mut s = Serializer { flags: 0, w: out };
    for i in 1..4 {
        s.serialize(1);
        if i == stop {
            return i;
        }
    }
    0
}

fn main() {
    let mut s = Vec::new();
    {
        let mut serializer = Serializer { flags: 0, w: &mut s };
        serializer.serialize(4);
    }
    run(&mut s);
    println!("{}", String::from_utf8(s).unwrap());

    let mut total = 10u64;
    let mut text = String::from(">");
    let mut st = Stats::new(&mut total, &mut text);
    st.add(1);
    feed(&mut st);
    let n = st.lines;
    println!("{total} {text} {n}");

    let mut bytes = Vec::new();
    let at = some(&mut bytes, 2);
    println!("{at} {}", bytes.len());
}
