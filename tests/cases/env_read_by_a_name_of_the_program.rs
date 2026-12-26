// A name of the program's own type, which is `AsRef<OsStr>`, reads the variable it names.
use std::ffi::OsStr;

struct Name(String);

impl AsRef<OsStr> for Name {
    fn as_ref(&self) -> &OsStr {
        OsStr::new(&self.0)
    }
}

pub fn run() -> String {
    let name = Name(String::from("BLOODCLAAT_CASE_UNSET"));
    let gone = std::env::var_os(&name).is_none();
    let absent = std::env::var(&name).is_err();
    let held = Name(String::from("PATH"));
    format!("{gone} {absent} {}", std::env::var_os(&held).is_some())
}
