//! An encoder over a `&mut` of its caller's writer whose making writes and may fail, finished for its error alone.
use std::io::{self, Write};

struct Core<W> {
    writer: W,
    tokens: u32,
    done: bool,
}

impl<W: Write> Core<W> {
    fn new(mut writer: W, magic: &str) -> io::Result<Self> {
        writer.write_all(magic.as_bytes())?;
        if magic.len() > 8 {
            return Err(io::Error::other("long"));
        }
        Ok(Core { writer, tokens: 0, done: false })
    }

    fn token(&mut self, t: &str) -> io::Result<()> {
        if t.is_empty() {
            return Err(io::Error::other("empty"));
        }
        self.tokens += 1;
        self.writer.write_all(t.as_bytes())
    }

    fn finish(self) -> io::Result<W> {
        if !self.done {
            return Err(io::Error::other("unfinished"));
        }
        Ok(self.writer)
    }
}

/// A sink of the program's own.
struct Sum {
    total: u64,
    len: usize,
}

impl Write for Sum {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.total += buf.iter().map(|b| *b as u64).sum::<u64>();
        self.len += buf.len();
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn walk<W: Write>(core: &mut Core<W>, tokens: &[&str]) -> io::Result<()> {
    for t in tokens {
        core.token(t)?;
    }
    core.done = tokens.len() > 1;
    Ok(())
}

fn encode(w: &mut impl Write, magic: &str, tokens: &[&str]) -> io::Result<()> {
    let mut core = Core::new(w, magic)?;
    walk(&mut core, tokens)?;
    core.finish().map(|_| ())
}

fn count<W: Write>(w: &mut W, tokens: &[&str]) -> io::Result<u32> {
    let mut core = Core::new(w, "n ")?;
    walk(&mut core, tokens)?;
    let n = core.tokens;
    core.finish()?;
    Ok(n)
}

fn main() -> io::Result<()> {
    let mut out: Vec<u8> = Vec::new();
    let tries: [(&str, &[&str]); 4] = [("magic ", &["a ", "b "]), ("far too long ", &["c "]), ("m ", &["d ", ""]), ("u ", &["e "])];
    for (magic, tokens) in tries {
        let done = encode(&mut out, magic, tokens);
        out.push(b'|');
        println!("{:?} {}", done.map_err(|e| e.to_string()), String::from_utf8_lossy(&out));
    }
    println!("{}", count(&mut out, &["x", "y", "z"])?);
    println!("{}", String::from_utf8_lossy(&out));
    let mut sum = Sum { total: 0, len: 0 };
    encode(&mut sum, "magic ", &["a", "b"])?;
    println!("{} {}", sum.total, sum.len);
    println!("{}", encode(&mut sum, "far too long ", &[]).is_err());
    println!("{} {}", sum.total, sum.len);
    Ok(())
}
