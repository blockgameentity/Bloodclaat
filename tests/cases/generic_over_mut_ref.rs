// A writer type parameter that is itself a `&mut`, as `serde_json::to_vec` gives `to_writer`: the value is
// held by the struct made with it, and `&mut W` in a copy reaches the value.
use std::io::Write;

struct Ser<W, F> {
    out: W,
    form: F,
    sent: u32,
}

struct Plain;

trait Form {
    fn one<W: ?Sized + Write>(&mut self, out: &mut W) -> std::io::Result<()>;
}

struct Key<'a, W> {
    ser: &'a mut Ser<W, Plain>,
}

trait Take {
    fn take(self, n: u8) -> std::io::Result<()>;
}

fn send<K: Take>(key: K, n: u8) -> std::io::Result<()> {
    key.take(n)
}

impl<W> Take for Key<'_, W> {
    fn take(self, n: u8) -> std::io::Result<()> {
        self.ser.sent += n as u32;
        Ok(())
    }
}

enum Part<'a, W> {
    Map { ser: &'a mut Ser<W, Plain> },
}

impl<W: Write> Part<'_, W> {
    fn entry(&mut self, n: u8) -> std::io::Result<()> {
        match self {
            Part::Map { ser } => {
                send(Key { ser: *ser }, n)?;
                ser.out.write_all(b".")
            }
        }
    }
}

impl Form for Plain {
    fn one<W: ?Sized + Write>(&mut self, out: &mut W) -> std::io::Result<()> {
        out.write_all(b"{")
    }
}

impl<W: Write> Ser<W, Plain> {
    fn new(out: W) -> Self {
        Ser { out, form: Plain, sent: 0 }
    }

    fn map(&mut self) -> std::io::Result<Part<'_, W>> {
        Ok(Part::Map { ser: self })
    }

    fn go(&mut self) -> std::io::Result<()> {
        self.form.one(&mut self.out)?;
        self.out.write_all(b"}")
    }
}

fn to_writer<W: Write>(out: W) -> std::io::Result<()> {
    let mut ser = Ser::new(out);
    ser.go()?;
    plus(&mut ser)
}

fn plus<W: Write>(ser: &mut Ser<W, Plain>) -> std::io::Result<()> {
    let mut part = ser.map()?;
    part.entry(b'+')?;
    println!("{}", ser.sent);
    Ok(())
}

fn main() {
    let mut v: Vec<u8> = Vec::new();
    let _ = to_writer(&mut v);
    let _ = to_writer(&mut v);
    println!("{}", String::from_utf8_lossy(&v));
}
