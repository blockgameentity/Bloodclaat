use std::io::{Cursor, Read, Seek, SeekFrom, Write};

fn put<W: Write>(w: &mut W, n: u32) -> std::io::Result<()> {
    w.write_all(&n.to_le_bytes())?;
    w.flush()
}

fn take<R: Read>(r: &mut R) -> std::io::Result<u32> {
    let mut four = [0u8; 4];
    r.read_exact(&mut four)?;
    Ok(u32::from_le_bytes(four))
}

fn run() -> std::io::Result<()> {
    let mut out = Cursor::new(Vec::new());
    put(&mut out, 7)?;
    put(&mut out, 0x0102_0304)?;
    println!("{} {}", out.position(), out.get_ref().len());
    out.seek(SeekFrom::Start(2))?;
    out.write_all(b"ab")?;
    write!(out, "{}", 9)?;
    out.set_position(12);
    let n = out.write(&[5, 6])?;
    println!("{} {} {:?}", n, out.position(), out.get_ref());
    let bytes: Vec<u8> = out.into_inner();

    let mut back = Cursor::new(&bytes[..]);
    println!("{}", take(&mut back)?);
    back.seek(SeekFrom::Current(-2))?;
    println!("{}", take(&mut back)?);
    let at = back.seek(SeekFrom::End(-3))?;
    let mut rest = Vec::new();
    let got = back.read_to_end(&mut rest)?;
    println!("{at} {got} {rest:?}");
    let mut small = [0u8; 3];
    println!("{}", back.read(&mut small)?);
    back.set_position(13);
    println!("{}", take(&mut back).is_err());
    println!("{} {}", back.position(), back.stream_position()?);
    println!("{}", back.seek(SeekFrom::Current(-20)).is_err());

    let mut text = Cursor::new(b"hello".to_vec());
    let mut s = String::from("> ");
    text.read_to_string(&mut s)?;
    text.rewind()?;
    println!("{s} {}", text.position());
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        println!("{e}");
    }
}
