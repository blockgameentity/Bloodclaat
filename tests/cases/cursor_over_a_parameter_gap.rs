//@ gap: into_inner
//@ gap: get_ref
// What a `Cursor<T>` holds, handed out as a `T`, as futures-util's own `Cursor` does: Blood's cursor holds bytes.
use std::io::Cursor;

pub struct Mine<T> {
    inner: Cursor<T>,
}

impl<T> Mine<T> {
    pub fn into_inner(self) -> T {
        self.inner.into_inner()
    }
    pub fn get_ref(&self) -> &T {
        self.inner.get_ref()
    }
    pub fn position(&self) -> u64 {
        self.inner.position()
    }
}

pub fn run() -> String {
    let c = Mine { inner: Cursor::new(vec![1u8, 2]) };
    let n = c.get_ref().len() as u64 + c.position();
    format!("{n} {:?}", c.into_inner())
}
