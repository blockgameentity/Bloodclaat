use std::ffi::OsStr;
use std::path::Path;

struct Name {
    text: String,
}

impl AsRef<OsStr> for Name {
    fn as_ref(&self) -> &OsStr {
        OsStr::new(&self.text)
    }
}

fn place(n: &Name) -> &Path {
    Path::new(n)
}

fn main() {
    let n = Name { text: "a/b.txt".to_string() };
    println!("{} {:?}", place(&n).display(), Path::new(&n).extension());
}
