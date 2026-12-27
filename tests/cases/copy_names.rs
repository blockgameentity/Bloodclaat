// Functions written once for each set of types they are given. One that is given only one goes by its own name, unless that name
// is taken where it is declared or called.
use std::fmt::{Debug, Write};
use std::io;

struct Log { lines: usize }

impl Log {
    fn line<W: Write>(&mut self, out: &mut W, text: &str) { self.lines += 1; writeln!(out, "{} {text}", self.lines).unwrap(); }
    fn each<T: Debug>(&mut self, out: &mut String, all: &[T]) { for one in all { self.line(out, &format!("{one:?}")); } }
    fn last<T: Debug>(&self, one: T) -> String { format!("{one:?} {}", self.lines) }
}

#[derive(Default)]
struct Upper(String);
impl Write for Upper { fn write_str(&mut self, s: &str) -> std::fmt::Result { self.0.push_str(&s.to_uppercase()); Ok(()) } }

struct Tally { put: usize }
impl Tally {
    fn put<T: Into<u64>>(&mut self, n: T) -> u64 { self.put += 1; n.into() * 2 }
    fn put_u8(&mut self, n: u8) -> u8 { self.put += 10; n }
}

trait Take { fn take_all(&mut self) -> usize; }
impl Take for Tally { fn take_all(&mut self) -> usize { std::mem::take(&mut self.put) } }

fn write_twice<W: Write>(w: &mut W, s: &str) { w.write_str(s).unwrap(); w.write_str(s).unwrap(); }
fn only<W: Write>(w: &mut W) { w.write_char('!').unwrap(); }
fn count<W: Write>(w: &mut W, n: usize) -> usize { write!(w, "{n}").unwrap(); n + 1 }

struct Page { rows: usize }
impl Page {
    fn head<W: io::Write>(&mut self, w: &mut W) -> io::Result<()> { self.rows += 1; w.write_all(b"head\n") }
    fn row<W: io::Write>(&mut self, w: &mut W, n: u8) -> io::Result<()> { self.rows += 1; w.write_all(&[b'0' + n, b'\n']) }
    fn foot<W: io::Write>(&self, w: &mut W) -> io::Result<usize> { w.write_all(b"foot\n")?; Ok(self.rows) }
    fn foot_len(&self) -> usize { self.rows * 5 }
}
fn save<W: io::Write>(w: &mut W, n: usize) -> io::Result<usize> { w.write_all(b"save\n")?; Ok(n) }
fn sent<W: io::Write>(mut w: W) -> io::Result<()> { w.write_all(b"sent\n")?; w.flush() }

fn pages() -> io::Result<()> {
    let mut held: Vec<u8> = Vec::new();
    let mut out = io::stdout().lock();
    let mut page = Page { rows: 0 };
    page.head(&mut out)?;
    page.row(&mut out, 1)?;
    page.row(&mut held, 2)?;
    let foot = page.foot(&mut held)?;
    let save = save(&mut held, foot)?;
    sent(&mut out)?;
    sent(&mut held)?;
    drop(out);
    println!("{foot} {save} {} {:?}", page.foot_len(), String::from_utf8_lossy(&held));
    Ok(())
}

fn main() {
    pages().unwrap();
    let mut log = Log { lines: 0 };
    let mut plain = String::new();
    log.line(&mut plain, "a");
    log.each(&mut plain, &[1, 2]);
    log.each(&mut plain, &["x"]);
    let mut loud = Upper::default();
    log.line(&mut loud, "b");
    write_twice(&mut plain, "p");
    write_twice(&mut loud, "q");
    only(&mut loud);
    let count = count(&mut plain, 4);
    println!("{plain:?} {:?} {count} {}", loud.0, log.last(Some(1)));
    let mut t = Tally { put: 0 };
    println!("{} {} {} {}", t.put(3u8), t.put(4u32), t.put_u8(5), t.put);
    println!("{} {}", t.take_all(), t.put);
}
