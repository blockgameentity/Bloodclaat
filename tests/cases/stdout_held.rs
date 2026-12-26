// Standard output holds back what follows the last line end, until a flush, a full buffer or the end
// of the program. A child that writes to the same place shows what had left before it ran.
use std::io::{self, BufWriter, Write};
use std::process::{Command, exit};

fn child(word: &str) {
    assert!(Command::new("echo").arg(word).status().unwrap().success());
}

fn main() {
    print!("held, ");
    child("child 1");
    println!("and out");
    child("child 2");
    print!("flushed, ");
    io::stdout().flush().unwrap();
    child("child 3");

    let mut out = io::stdout().lock();
    out.write_all(b"line\ntail ").unwrap();
    child("child 4");
    write!(out, "more {} ", 7).unwrap();
    child("child 5");
    // Past 1,024 bytes the first part leaves, and what is as large as the buffer is not held at all.
    out.write_all(&[b'a'; 1000]).unwrap();
    child("child 6");
    out.write_all(&[b'b'; 100]).unwrap();
    child("child 7");
    out.write_all(&[b'c'; 1024]).unwrap();
    child("child 8");
    // A line end that was held leaves with the next write.
    out.write_all(b"x\n").unwrap();
    out.write_all(b"y").unwrap();
    child("child 9");
    drop(out);

    {
        let mut held = BufWriter::new(io::stdout());
        write!(held, "buffered ").unwrap();
        child("child 10");
        held.flush().unwrap();
        child("child 11");
        write!(held, "to the end").unwrap();
    }
    child("child 12");
    eprint!("errors are not held");
    exit(3);
}
