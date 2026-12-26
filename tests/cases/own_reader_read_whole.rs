// `read_to_end`, `read_to_string` and `read_exact` of a program's reader that writes only `read`, also of
// one made for the call, which ends with its statement.
use std::io::{self, Read};

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Reader<'a> {
    data: &'a [u8],
    held: Vec<Loud>,
    calls: u32,
    fails_at: u32,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8], fails_at: u32) -> Self {
        Reader { data, held: vec![Loud("one"), Loud("two")], calls: 0, fails_at }
    }
}

impl Read for Reader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.calls += 1;
        if self.calls == 2 {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "again"));
        }
        if self.calls == self.fails_at {
            return Err(io::Error::other("broken"));
        }
        let n = self.data.len().min(buf.len()).min(3);
        buf[..n].copy_from_slice(&self.data[..n]);
        self.data = &self.data[n..];
        Ok(n)
    }
}

fn unpack(kind: u8, data: &[u8]) -> Result<Vec<u8>, io::Error> {
    let mut out = vec![7];
    match kind {
        0 => out.extend_from_slice(data),
        1 => {
            Reader::new(data, 0).read_to_end(&mut out)?;
        }
        _ => {
            Reader::new(data, 3).read_to_end(&mut out)?;
        }
    }
    println!("done");
    Ok(out)
}

fn text(data: &[u8], fails_at: u32) -> (Result<usize, String>, String) {
    let mut out = "<".to_string();
    let mut reader = Reader::new(data, fails_at);
    let n = reader.read_to_string(&mut out).map_err(|e| e.to_string());
    println!("{} calls, {} held", reader.calls, reader.held.len());
    (n, out)
}

fn head(data: &[u8]) -> Result<[u8; 5], String> {
    let mut buf = [0; 5];
    let mut reader = Reader::new(data, 0);
    reader.read_exact(&mut buf).map_err(|e| format!("{:?} {e}", e.kind()))?;
    println!("left {}", reader.data.len());
    Ok(buf)
}

fn main() {
    println!("{:?}", unpack(0, b"abc"));
    println!("{:?}", unpack(1, b"abcdefgh"));
    println!("{:?}", unpack(2, b"abcdefgh").map_err(|e| e.to_string()));
    println!("{:?}", text("h\u{e9}llo".as_bytes(), 0));
    println!("{:?}", text(b"ab\xff\xfe", 0));
    println!("{:?}", text(b"abcdef", 4));
    println!("{:?}", head(b"abcdefgh"));
    println!("{:?}", head(b"abc"));
}
