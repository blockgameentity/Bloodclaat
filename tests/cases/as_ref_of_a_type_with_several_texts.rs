// A type of the program that is text to several of std's traits: the call says which answers.
use std::ffi::OsStr;
use std::path::Path;

struct Name(String);

impl AsRef<OsStr> for Name {
    fn as_ref(&self) -> &OsStr {
        OsStr::new(&self.0)
    }
}

impl AsRef<Path> for Name {
    fn as_ref(&self) -> &Path {
        Path::new("as a path")
    }
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        "as str"
    }
}

pub fn run() -> String {
    let name = Name(String::from("as os"));
    let os: &OsStr = OsStr::new(&name);
    let path: &Path = Path::new(&name);
    let written: &str = name.as_ref();
    let asked: &OsStr = name.as_ref();
    let same = OsStr::new(&name) == OsStr::new("as os");
    format!(
        "{} {} {} {} {}",
        os.to_string_lossy(),
        path.display(),
        written,
        asked.to_string_lossy(),
        same
    )
}
