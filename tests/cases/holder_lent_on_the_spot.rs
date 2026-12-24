//! A struct that holds a `&mut`, made in a call's argument, lent to it and gone after it.

struct Log {
    lines: Vec<u32>,
}

struct Writer<'a> {
    log: &'a mut Log,
    base: u32,
}

fn put(w: &mut Writer, v: u32) -> u32 {
    w.log.lines.push(w.base + v);
    w.log.lines.len() as u32
}

fn emit(log: &mut Log) -> u32 {
    let n = put(&mut Writer { log, base: 10 }, 1);
    let _ = put(&mut Writer { log, base: 30 }, n);
    log.lines.push(n);
    put(&mut Writer { log, base: 20 }, n)
}

pub fn run() -> String {
    let mut log = Log { lines: Vec::new() };
    let n = emit(&mut log);
    format!("{n} {:?}", log.lines)
}
