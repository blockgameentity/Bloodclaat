// A file reached through a getter of a generic holder, and read and written there.
use std::fs::File;
use std::io::{Read, Seek, Write};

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
    let path = std::env::temp_dir().join("bloodclaat_case_file_behind_a_generic_getter");
    let file = File::options().read(true).write(true).create(true).truncate(true).open(&path).unwrap();
    let mut n = Named { name: "scratch".to_string(), file };
    let first = n.put(b"abc");
    let second = n.put(b"def");
    let at = n.file.stream_position().unwrap();
    n.file.rewind().unwrap();
    let mut text = String::new();
    let read = n.slurp(&mut text);
    let third = n.put(b"g");
    println!("{} {first} {second} {at} {read} {text} {third} {}", n.name, n.length());
    std::fs::remove_file(&path).unwrap();
}
