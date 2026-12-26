// `String`, `OsString` and `PathBuf` are one type here; a call that names one reaches its own impl.
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

trait Factory {
    fn make() -> u32;
}

impl Factory for String {
    fn make() -> u32 {
        1
    }
}

impl Factory for Box<str> {
    fn make() -> u32 {
        2
    }
}

impl Factory for OsString {
    fn make() -> u32 {
        3
    }
}

impl Factory for PathBuf {
    fn make() -> u32 {
        4
    }
}

trait Seen {
    fn seen(&self) -> u32;
}

impl Seen for &str {
    fn seen(&self) -> u32 {
        5
    }
}

impl Seen for &OsStr {
    fn seen(&self) -> u32 {
        6
    }
}

impl Seen for &Path {
    fn seen(&self) -> u32 {
        7
    }
}

pub fn run() -> String {
    let text = "a";
    let os = OsStr::new("b");
    let path = Path::new("c");
    format!(
        "{} {} {} {} {} {}",
        <String as Factory>::make(),
        <OsString as Factory>::make(),
        <PathBuf as Factory>::make(),
        text.seen(),
        os.seen(),
        path.seen()
    )
}
