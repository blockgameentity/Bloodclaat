//! `match x { Ok(v) => v, Err(e) => return Err(e) }` around what makes a holder is `x?`: the shape of
//! serde_json's `Value::serialize`. The writer below it is declared in the function that uses it, as
//! that of `Display for Value`, and is flushed through the trait's path.
use std::fmt;
use std::io::{self, Write};

macro_rules! tri {
    ($e:expr) => {
        match $e {
            Ok(value) => value,
            Err(err) => return Err(err),
        }
    };
}

struct Ser<W> {
    out: W,
}

enum Part<'a, W> {
    Map { ser: &'a mut Ser<W>, first: bool },
}

impl<W: Write> Ser<W> {
    fn new(out: W) -> Self {
        Ser { out }
    }

    fn map(&mut self, len: usize) -> Result<Part<'_, W>, String> {
        tri!(self.out.write_all(b"{").map_err(|e| e.to_string()));
        if len > 3 {
            return Err(format!("{len} is too many"));
        }
        Ok(Part::Map { ser: self, first: true })
    }
}

impl<W: Write> Part<'_, W> {
    fn entry(&mut self, key: &str, value: &Tree) -> Result<(), String> {
        match self {
            Part::Map { ser, first } => {
                if !*first {
                    tri!(ser.out.write_all(b",").map_err(|e| e.to_string()));
                }
                *first = false;
                tri!(ser.out.write_all(key.as_bytes()).map_err(|e| e.to_string()));
                tri!(ser.out.write_all(b":").map_err(|e| e.to_string()));
                value.write(ser)
            }
        }
    }

    fn end(&mut self) -> Result<(), String> {
        match self {
            Part::Map { ser, .. } => ser.out.write_all(b"}").map_err(|e| e.to_string()),
        }
    }
}

enum Tree {
    Leaf(u32),
    Map(Vec<(String, Tree)>),
}

impl Tree {
    fn write<W: Write>(&self, ser: &mut Ser<W>) -> Result<(), String> {
        match self {
            Tree::Leaf(n) => ser.out.write_all(n.to_string().as_bytes()).map_err(|e| e.to_string()),
            Tree::Map(list) => {
                let mut part = tri!(ser.map(list.len()));
                for (key, value) in list {
                    tri!(part.entry(key, value));
                }
                part.end()
            }
        }
    }
}

fn to_writer<W: Write>(writer: W, tree: &Tree) -> Result<(), String> {
    let mut ser = Ser::new(writer);
    tree.write(&mut ser)
}

impl fmt::Display for Tree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        struct Buffered<'a, 'b> {
            inner: &'a mut fmt::Formatter<'b>,
            buf: [u8; 4],
            len: usize,
        }

        impl io::Write for Buffered<'_, '_> {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                tri!(self.write_all(buf));
                Ok(buf.len())
            }

            fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
                if self.len + buf.len() > self.buf.len() {
                    tri!(self.flush());
                    if buf.len() > self.buf.len() {
                        return put(self.inner, buf);
                    }
                }
                self.buf[self.len..self.len + buf.len()].copy_from_slice(buf);
                self.len += buf.len();
                Ok(())
            }

            fn flush(&mut self) -> io::Result<()> {
                let len = std::mem::replace(&mut self.len, 0);
                put(self.inner, &self.buf[..len])
            }
        }

        fn put(f: &mut fmt::Formatter, buf: &[u8]) -> io::Result<()> {
            let s = std::str::from_utf8(buf).unwrap();
            f.write_str(s).map_err(|_| io::Error::new(io::ErrorKind::Other, "fmt error"))
        }

        let mut wr = Buffered { inner: f, buf: [0; 4], len: 0 };
        tri!(to_writer(&mut wr, self).map_err(|_| fmt::Error));
        io::Write::flush(&mut wr).map_err(|_| fmt::Error)
    }
}

fn leaf(name: &str, n: u32) -> (String, Tree) {
    (name.to_string(), Tree::Leaf(n))
}

pub fn run() -> String {
    let inner = Tree::Map(vec![leaf("long_name", 10), leaf("b", 2)]);
    let tree = Tree::Map(vec![leaf("a", 1), ("m".to_string(), inner), leaf("z", 123456)]);
    let mut ser = Ser { out: Vec::new() };
    let done = tree.write(&mut ser);
    let mut out = format!("{done:?} {}\n{tree}\n", String::from_utf8(ser.out).unwrap());
    let wide = Tree::Map(vec![leaf("a", 1), leaf("b", 1), leaf("c", 1), leaf("d", 1)]);
    let mut ser = Ser { out: Vec::new() };
    let done = Tree::Map(vec![leaf("k", 5), ("w".to_string(), wide)]).write(&mut ser);
    out.push_str(&format!("{done:?} {}", String::from_utf8(ser.out).unwrap()));
    out
}
