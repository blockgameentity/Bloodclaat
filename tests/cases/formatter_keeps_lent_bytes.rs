// A formatter holding `&'a [u8]` in a serializer held by `&mut`, as serde_json's PrettyFormatter in
// `Compound`: a holder moves the whole, so the formatter keeps its own copy of the bytes.
use std::io::Write;

struct Ser<W, F> {
    out: W,
    form: F,
    sent: u32,
}

struct Plain<'p> {
    sep: &'p [u8],
}

trait Form {
    fn one<W: ?Sized + Write>(&mut self, out: &mut W) -> std::io::Result<()>;
}

struct Key<'a, 'p, W> {
    ser: &'a mut Ser<W, Plain<'p>>,
}

trait Take {
    fn take(self, n: u8) -> std::io::Result<()>;
}

fn send<K: Take>(key: K, n: u8) -> std::io::Result<()> {
    key.take(n)
}

impl<W> Take for Key<'_, '_, W> {
    fn take(self, n: u8) -> std::io::Result<()> {
        self.ser.sent += n as u32;
        Ok(())
    }
}

enum Part<'a, 'p, W> {
    Map { ser: &'a mut Ser<W, Plain<'p>> },
}

impl<'p, W: Write> Part<'_, 'p, W> {
    fn entry(&mut self, n: u8) -> std::io::Result<()> {
        match self {
            Part::Map { ser } => {
                send(Key { ser: *ser }, n)?;
                ser.out.write_all(b".")
            }
        }
    }
}

impl Form for Plain<'_> {
    fn one<W: ?Sized + Write>(&mut self, out: &mut W) -> std::io::Result<()> {
        out.write_all(self.sep)
    }
}

impl<'p, W: Write> Ser<W, Plain<'p>> {
    fn new(out: W, sep: &'p [u8]) -> Self {
        Ser { out, form: Plain { sep }, sent: 0 }
    }

    fn map(&mut self) -> std::io::Result<Part<'_, 'p, W>> {
        Ok(Part::Map { ser: self })
    }

    fn go(&mut self) -> std::io::Result<()> {
        self.form.one(&mut self.out)?;
        self.out.write_all(b"}")
    }
}

fn to_writer<W: Write>(out: W, sep: &[u8]) -> std::io::Result<()> {
    let mut ser = Ser::new(out, sep);
    ser.go()?;
    plus(&mut ser)
}

fn plus<'p, W: Write>(ser: &mut Ser<W, Plain<'p>>) -> std::io::Result<()> {
    let mut part = ser.map()?;
    part.entry(b'+')?;
    println!("{}", ser.sent);
    Ok(())
}

fn spaced() -> Plain<'static> {
    Plain { sep: b"  " }
}

fn main() {
    let mut v: Vec<u8> = Vec::new();
    let dots = vec![b'.', b':'];
    let _ = to_writer(&mut v, &dots[..]);
    let _ = to_writer(&mut v, &dots[..]);
    let mut out = Vec::new();
    let mut own = spaced();
    let _ = own.one(&mut out);
    println!("{}", String::from_utf8_lossy(&v));
    println!("[{}]", String::from_utf8_lossy(&out));
}
