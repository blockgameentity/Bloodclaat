//! `CStr` and `CString`: exact bytes, the pointer C gets, and Rust's printing and errors.
use std::ffi::{c_char, CStr, CString};

const NAME: &CStr = unsafe { CStr::from_bytes_with_nul_unchecked(b"VK_KHR_surface\0") };
const ODD: &CStr = c"a\n\"b\\'$\x01\x7f\xff é";

#[derive(Debug, Default)]
struct Layer<'a> {
    name: &'a CStr,
    owned: CString,
}

unsafe fn length(mut p: *const c_char) -> usize {
    let mut n = 0;
    while unsafe { *p } != 0 {
        p = unsafe { p.add(1) };
        n += 1;
    }
    n
}

fn literals() -> String {
    let e = c"";
    let raw = c"\xff\xc3(";
    format!(
        "{NAME:?} {ODD:?} {raw:?} {:?} {:?} {:?} {:?} {} {} {} {:?}",
        NAME.to_bytes(),
        ODD.to_bytes_with_nul(),
        NAME.to_str(),
        NAME.count_bytes(),
        raw.to_string_lossy(),
        e.is_empty(),
        ODD.to_string_lossy(),
        ODD.to_str().map(|s| s.len())
    )
}

fn built() -> String {
    let a = CString::new("héllo").unwrap();
    let b = CString::new(vec![98u8, 99]).unwrap();
    let owned: CString = NAME.to_owned();
    let bad = CString::new("a\0b").unwrap_err();
    let l = Layer { name: &a, owned: b.clone() };
    format!(
        "{a:?} {:?} {} {} {} {bad:?} {bad} {l:?} {:?} {:?}",
        a.as_bytes_with_nul(),
        a.as_c_str() == a.as_c_str(),
        *b < *a,
        owned.as_c_str() == NAME,
        Layer::default(),
        [NAME, c"z"]
    )
}

fn parsed() -> String {
    let mut o = String::new();
    for b in [&b"ab\0"[..], b"a\0b\0", b"ab", b"\0"] {
        match CStr::from_bytes_with_nul(b) {
            Ok(s) => o.push_str(&format!("{s:?} ")),
            Err(e) => o.push_str(&format!("{e:?}/{e} ")),
        }
        match CStr::from_bytes_until_nul(b) {
            Ok(s) => o.push_str(&format!("{s:?} ")),
            Err(e) => o.push_str(&format!("{e:?}/{e} ")),
        }
    }
    o
}

fn pointers() -> String {
    let owned = CString::new("four").unwrap();
    let p = owned.as_ptr();
    let back = unsafe { CStr::from_ptr(p) };
    let same = NAME.as_ptr() == NAME.as_ptr();
    format!("{} {} {back:?} {same}", unsafe { length(NAME.as_ptr()) }, unsafe { length(p) })
}

pub fn run() -> String {
    format!("{}\n{}\n{}\n{}\n", literals(), built(), parsed(), pointers())
}
