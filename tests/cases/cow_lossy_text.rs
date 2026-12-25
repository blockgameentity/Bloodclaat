// `to_string_lossy` where the program asks which of the two a `Cow` holds: a path's text is
// borrowed, a C string's is its own where something was replaced.
use std::borrow::Cow;
use std::ffi::{CStr, CString, OsStr};
use std::path::Path;

fn which(text: Cow<'_, str>) -> String {
    match text {
        Cow::Borrowed(s) => format!("borrowed {s}"),
        Cow::Owned(s) => format!("owned {s}"),
    }
}

fn c_text(name: &CStr) -> String {
    which(name.to_string_lossy())
}

pub fn run() -> String {
    let good = CString::new("abc").unwrap();
    let bad = CString::new(vec![b'a', 0xff, b'b']).unwrap();
    let path = Path::new("/tmp/x");
    let name = OsStr::new("y.txt");
    [c_text(&good), c_text(&bad), which(path.to_string_lossy()), which(name.to_string_lossy())].join(", ")
}
