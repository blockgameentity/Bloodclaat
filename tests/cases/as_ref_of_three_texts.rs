use std::ffi::OsStr;
use std::path::Path;

struct Name {
    a: String,
    b: String,
    c: String,
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.a
    }
}

impl AsRef<OsStr> for Name {
    fn as_ref(&self) -> &OsStr {
        OsStr::new(&self.c)
    }
}

impl AsRef<Path> for Name {
    fn as_ref(&self) -> &Path {
        Path::new(&self.b)
    }
}

fn text(x: impl AsRef<str>) -> String {
    x.as_ref().to_string()
}

fn at(x: impl AsRef<Path>) -> String {
    x.as_ref().display().to_string()
}

fn os(x: impl AsRef<OsStr>) -> String {
    x.as_ref().to_string_lossy().into_owned()
}

fn main() {
    let n = || Name { a: "text".to_string(), b: "path".to_string(), c: "os".to_string() };
    println!("{} {} {}", text(n()), at(n()), os(n()));
    let m = n();
    let p: &Path = m.as_ref();
    let s: &str = m.as_ref();
    let o: &OsStr = m.as_ref();
    println!("{} {} {:?} {}", p.display(), s, o, Path::new(&m).display());
}
