//! `take` of a borrowed file or stream, held in a local and in a struct.
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;

struct Contents<'a> {
    inner: io::Take<&'a mut std::fs::File>,
    short: bool,
}

impl Read for Contents<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let read = self.inner.read(buf)?;
        if read == 0 && !buf.is_empty() && self.inner.limit() != 0 {
            self.short = true;
        }
        Ok(read)
    }
}

fn contents(file: &mut std::fs::File, len: u64) -> String {
    let mut contents = Contents {
        inner: file.take(len),
        short: false,
    };
    let mut out = String::new();
    let mut buf = [0u8; 3];
    loop {
        let n = contents.read(&mut buf).unwrap();
        out += &format!("{n}:{:?} {};", &buf[..n], contents.inner.limit());
        if n == 0 {
            break;
        }
    }
    format!("{out} {}", contents.short)
}

fn files() -> io::Result<String> {
    let dir = std::env::temp_dir().join(format!("bloodclaat-take-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("f");
    std::fs::write(&path, b"0123456789\xff")?;
    let mut file = std::fs::File::open(&path)?;
    let mut part = String::new();
    let n = (&mut file).take(4).read_to_string(&mut part)?;
    let mut head = (&mut file).take(3);
    let mut bytes = vec![b'>'];
    let m = head.read_to_end(&mut bytes)?;
    let after = head.limit();
    head.set_limit(1);
    let again = head.read_to_end(&mut bytes)?;
    let mut out = format!("{n} {part} {m} {bytes:?} {after} {again}\n");
    out += &contents(&mut file, 2);
    out += "\n";
    out += &contents(&mut file, 9);
    let mut file = std::fs::File::open(&path)?;
    let bad = (&mut file).take(20).read_to_string(&mut part);
    out += &format!("\n{:?} {part}", bad.map_err(|e| e.kind()));
    std::fs::remove_dir_all(&dir)?;
    Ok(out)
}

fn streams() -> io::Result<String> {
    let (mut near, far) = UnixStream::pair()?;
    (&far).write_all(b"abcdef")?;
    drop(far);
    let mut first = [0u8; 8];
    let n = (&mut near).take(2).read(&mut first)?;
    let mut rest = String::new();
    near.read_to_string(&mut rest)?;
    Ok(format!("{n} {first:?} {rest}"))
}

pub fn run() -> String {
    files().unwrap() + "\n" + &streams().unwrap()
}
