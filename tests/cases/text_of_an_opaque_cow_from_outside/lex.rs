use std::ffi::OsStr;
use std::fmt::Display;

pub struct Parsed<'s> {
    pub inner: &'s OsStr,
}

impl<'s> Parsed<'s> {
    pub fn display(&self) -> impl Display + 's {
        self.inner.to_string_lossy()
    }
}

/// Asks which a `Cow` of text is, so that every one of them carries it.
pub fn borrowed(s: &str) -> bool {
    matches!(OsStr::new(s).to_string_lossy(), std::borrow::Cow::Borrowed(_))
}
