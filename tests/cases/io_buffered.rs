use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::process::{Command, Stdio};

struct Log {
    out: BufWriter<File>,
}

pub fn run() -> String {
    let mut out = String::new();
    let path = std::env::temp_dir().join(format!("bc_buffered_{}", std::process::id()));
    let size = |path: &std::path::PathBuf| std::fs::read_to_string(path).unwrap().len();
    let mut log = Log { out: BufWriter::new(File::create(&path).unwrap()) };
    log.out.write_all(b"head\r\n").unwrap();
    for i in 0..3 {
        writeln!(log.out, "line {i}").unwrap();
    }
    out.push_str(&format!("{}\n", size(&path)));
    log.out.flush().unwrap();
    out.push_str(&format!("{}\n", size(&path)));
    // Past the buffer's size it writes what it holds first.
    let long = "x".repeat(5000);
    for _ in 0..3 {
        log.out.write_all(long.as_bytes()).unwrap();
        out.push_str(&format!("{}\n", size(&path)));
    }
    log.out.write_all(b"\ntail").unwrap();
    drop(log);
    out.push_str(&format!("{}\n", size(&path)));

    let reader = BufReader::new(File::open(&path).unwrap());
    for line in reader.lines() {
        let line = line.unwrap();
        if line.len() < 100 {
            out.push_str(&line);
            out.push(';');
        }
    }
    let mut count = 0;
    for line in std::io::BufReader::new(File::open(&path).unwrap()).lines() {
        count += line.unwrap().len();
    }
    out.push_str(&format!("\n{count}"));
    let mut reader = BufReader::new(File::open(&path).unwrap());
    let mut first = String::new();
    let n = reader.read_line(&mut first).unwrap();
    let mut some = [0u8; 9];
    reader.read_exact(&mut some).unwrap();
    let mut rest = String::new();
    let m = reader.read_to_string(&mut rest).unwrap();
    out.push_str(&format!("\n{n} {first:?} {:?} {m}\n", std::str::from_utf8(&some).unwrap()));
    let mut again = String::new();
    out.push_str(&format!("{}\n", reader.read_line(&mut again).unwrap()));

    let mut at = BufWriter::new(File::create(&path).unwrap());
    at.write_all(b"0123456789").unwrap();
    at.seek(SeekFrom::Start(2)).unwrap();
    at.write_all(b"ab").unwrap();
    drop(at);
    let now = std::fs::read_to_string(&path).unwrap();
    out.push_str(&now);
    out.push('\n');

    let mut child = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut to = BufWriter::new(child.stdin.take().unwrap());
    writeln!(to, "one").unwrap();
    writeln!(to, "two").unwrap();
    drop(to);
    let from = BufReader::new(child.stdout.take().unwrap());
    for line in from.lines() {
        out.push_str(&format!("child said {}\n", line.unwrap()));
    }
    child.wait().unwrap();
    std::fs::remove_file(&path).unwrap();
    out
}

fn main() {
    print!("{}", run());
}
