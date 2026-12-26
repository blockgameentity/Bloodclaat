// Which impl a call reaches where `String`, `OsString` and `PathBuf`, one type here, each have one.
use std::ffi::OsString;
use std::path::PathBuf;

trait Named {
    fn id(&self) -> u32;
    fn kind() -> u32 {
        10
    }
}

impl Named for String {
    fn id(&self) -> u32 {
        1
    }
}

impl Named for OsString {
    fn id(&self) -> u32 {
        3
    }
}

impl Named for PathBuf {
    fn id(&self) -> u32 {
        4
    }
}

struct S;

trait Take<T> {
    fn take(&self, t: T) -> u32;
}

impl Take<String> for S {
    fn take(&self, _: String) -> u32 {
        1
    }
}

impl Take<OsString> for S {
    fn take(&self, _: OsString) -> u32 {
        3
    }
}

impl Take<PathBuf> for S {
    fn take(&self, _: PathBuf) -> u32 {
        4
    }
}

pub fn run() -> String {
    let s = String::from("s");
    let o = OsString::from("o");
    let p = PathBuf::from("p");
    format!(
        "{} {} {} {} {} {} {} {} {}",
        s.id(),
        o.id(),
        p.id(),
        
        
        
        <String as Named>::kind(),
        <OsString as Named>::kind(),
        <PathBuf as Named>::kind(),
        S.take(s.clone()),
        S.take(o.clone()),
        S.take(p.clone())
    )
}
