// A file reached through a getter of a generic holder, and read and written there.
use std::fs::File;
use std::io::{Read, Write};

struct Named<F> {
    name: String,
    file: F,
}

impl<F> Named<F> {
    fn as_file(&self) -> &F {
        &self.file
    }

    fn as_file_mut(&mut self) -> &mut F {
        &mut self.file
    }
}

impl Named<File> {
    fn put(&mut self, buf: &[u8]) -> usize {
        self.as_file_mut().write(buf).unwrap()
    }

    fn slurp(&mut self, buf: &mut String) -> usize {
        self.as_file_mut().read_to_string(buf).unwrap()
    }

    fn length(&self) -> u64 {
        self.as_file().metadata().unwrap().len()
    }
}

fn main() {
    let file = File::options().read(true).write(true).open("/dev/null").unwrap();
    let mut n = Named { name: "null".to_string(), file };
    let mut text = String::new();
    let wrote = n.put(b"abc");
    let read = n.slurp(&mut text);
    println!("{} {} {} {}", n.name, wrote, read, n.length());
}

impl Read for &Named<File> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.as_file().read(buf)
    }

    fn read_to_string(&mut self, buf: &mut String) -> std::io::Result<usize> {
        self.as_file().read_to_string(buf)
    }
}

impl Write for &Named<File> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.as_file().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.as_file().flush()
    }
}
