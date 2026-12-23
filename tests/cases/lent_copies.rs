// A `Vec` or a `CStr` lent by reference is cloned where it is kept, and a `try_from` that cannot fail names its `Result`.
use std::ffi::{CStr, CString};
use std::borrow::Cow;

trait Name {
    fn owned(&self) -> CString;
}

impl Name for Vec<u8> {
    fn owned(&self) -> CString {
        CString::new(self.as_slice()).unwrap()
    }
}

struct Bytes(Vec<u8>);

impl Bytes {
    fn name(&self) -> CString {
        CString::new(self.0.clone()).unwrap()
    }
    fn lent(v: &Vec<u8>) -> CString {
        CString::new(&v[..]).unwrap()
    }
    fn by_ref(v: &Vec<u8>) -> CString {
        CString::new(v as &[u8]).unwrap()
    }
    fn vec_ref(v: &Vec<u8>) -> CString {
        CString::new(v.clone()).unwrap()
    }
}

fn path(bytes: &[u8]) -> Option<Cow<'_, CStr>> {
    let s = CStr::from_bytes_with_nul(bytes).ok()?;
    let t: Cow<'_, CStr> = s.into();
    Some(t.into_owned().into())
}

fn narrow(value: u64) -> Result<usize, u32> {
    let v = usize::try_from(value).map_err(|_| 7u32)?;
    Ok(v + 1)
}

fn main() {
    let v = b"abc".to_vec();
    println!("{}", v.owned().to_bytes().len());
    println!("{}", Bytes(v.clone()).name().to_bytes().len());
    println!("{}", Bytes::lent(&v).to_bytes().len() + Bytes::by_ref(&v).to_bytes().len() + Bytes::vec_ref(&v).to_bytes().len());
    println!("{}", path(b"xy\0").unwrap().to_bytes().len());
    println!("{}", narrow(4).unwrap());
}
