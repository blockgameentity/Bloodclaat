use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};

fn header(out: &mut impl Write, n: u32) -> std::io::Result<()> {
    out.write_all(b"head ")?;
    writeln!(out, "{n}")
}

fn twice<W: Write>(out: &mut W) -> std::io::Result<()> {
    header(out, 1)?;
    header(out, 2)?;
    out.flush()
}

fn count(reader: impl BufRead) -> usize {
    reader.lines().map_while(|l| l.ok()).count()
}

fn tail<R: Read + Seek>(from: &mut R, at: u64) -> std::io::Result<String> {
    from.seek(SeekFrom::Start(at))?;
    let mut text = String::new();
    from.read_to_string(&mut text)?;
    Ok(text)
}

struct Log {
    out: BufWriter<File>,
}

pub fn run() -> String {
    let mut out = String::new();
    let path = std::env::temp_dir().join(format!("bc_generic_{}", std::process::id()));
    let mut log = Log { out: BufWriter::new(File::create(&path).unwrap()) };
    twice(&mut log.out).unwrap();
    header(&mut log.out, 3).unwrap();
    drop(log);
    let mut bytes: Vec<u8> = Vec::new();
    twice(&mut bytes).unwrap();
    out.push_str(&String::from_utf8_lossy(&bytes));
    let mut file = File::open(&path).unwrap();
    let rest = tail(&mut file, 7).unwrap();
    out.push_str(&rest);
    let n = count(BufReader::new(File::open(&path).unwrap()));
    out.push_str(&format!("{n}\n"));
    twice(&mut std::io::stdout()).unwrap();
    std::fs::remove_file(&path).unwrap();
    out
}

fn main() {
    print!("{}", run());
}
