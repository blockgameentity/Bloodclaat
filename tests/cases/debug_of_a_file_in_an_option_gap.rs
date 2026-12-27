//@ gap: Debug of std::File
// Rust shows a file by its descriptor and its path, as in the key log of rustls: what is shown changes from run to run.
use std::fmt;
use std::fs::File;

struct Log {
    file: Option<File>,
}

impl fmt::Debug for Log {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Log").field("file", &self.file).finish()
    }
}

fn main() {
    println!("{:?}", Log { file: None });
}
