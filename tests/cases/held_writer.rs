//! A writer kept in a struct whose making may fail, over the caller's buffered file, as an archive
//! encoder is: what the caller wrote before comes first, what it writes after comes last, however
//! the struct ends.

use std::fs::File;
use std::io::{self, BufWriter, Write};

struct Encoder<W> {
    writer: W,
    tokens: usize,
}

impl<W: Write> Encoder<W> {
    fn new(mut writer: W) -> io::Result<Self> {
        writer.write_all(b"(")?;
        Ok(Self { writer, tokens: 0 })
    }

    fn token(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.tokens += 1;
        self.writer.write_all(bytes)
    }

    fn finish(self) -> io::Result<W> {
        if self.tokens == 0 {
            return Err(io::Error::new(io::ErrorKind::Other, "nothing written"));
        }
        Ok(self.writer)
    }
}

fn encode(w: &mut (impl Write + ?Sized), tokens: &[&[u8]]) -> io::Result<()> {
    let mut encoder = Encoder::new(w)?;
    for token in tokens {
        encoder.token(token)?;
    }
    encoder.finish().map(|_| ())
}

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!("held-writer-{}", std::process::id()));
    let mut writer = BufWriter::new(File::create(&path)?);
    writer.write_all(b"a")?;
    encode(&mut writer, &[b"b", b"c"])?;
    writer.write_all(b"d")?;
    println!("{:?}", encode(&mut writer, &[]).map_err(|error| error.to_string()));
    write!(writer, "e{}", 1)?;
    writer.flush()?;
    println!("{}", std::fs::read_to_string(&path)?);
    encode(&mut io::stdout().lock(), &[b"f", b"g"])?;
    println!();
    std::fs::remove_file(&path)?;
    Ok(())
}
