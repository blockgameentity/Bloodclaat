//! A struct that holds a `&mut` of a field of a value the caller lent.

struct Log {
    lines: Vec<u32>,
}

struct Writer<'a> {
    log: &'a mut Log,
}

impl Writer<'_> {
    fn put(&mut self, v: u32) {
        self.log.lines.push(v);
    }
}

struct Emitter {
    log: Log,
    count: u32,
}

impl Emitter {
    fn emit(&mut self) {
        let mut w = Writer { log: &mut self.log };
        w.put(1);
        w.put(2);
        w.put(3);
    }
}

pub fn run() -> String {
    let mut e = Emitter { log: Log { lines: Vec::new() }, count: 0 };
    e.emit();
    e.emit();
    format!("{} {:?}", e.count, e.log.lines)
}
