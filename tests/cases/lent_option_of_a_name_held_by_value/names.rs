use std::hash::{Hash, Hasher};
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Name<'a>(Inner<'a>);
#[derive(Clone, Eq)]
enum Inner<'a> { Borrowed(&'a str), Owned(String) }
impl<'a> Name<'a> {
    pub fn borrow(&'a self) -> Self { Self(match self { Self(Inner::Borrowed(s)) => Inner::Borrowed(s), Self(Inner::Owned(s)) => Inner::Borrowed(s.as_str()) }) }
    pub fn to_owned(&self) -> Name<'static> { Name(Inner::Owned(match &self.0 { Inner::Borrowed(s) => s.to_string(), Inner::Owned(s) => s.clone() })) }
}
impl AsRef<str> for Name<'_> { fn as_ref(&self) -> &str { match self { Self(Inner::Borrowed(s)) => s, Self(Inner::Owned(s)) => s.as_str() } } }
impl<'a> TryFrom<&'a str> for Name<'a> { type Error = u8; fn try_from(s: &'a str) -> Result<Self, u8> { if s.is_empty() { Err(1) } else { Ok(Name(Inner::Borrowed(s))) } } }
impl PartialEq for Inner<'_> { fn eq(&self, o: &Self) -> bool { self.text().eq_ignore_ascii_case(o.text()) } }
impl Hash for Inner<'_> { fn hash<H: Hasher>(&self, h: &mut H) { self.text().to_ascii_lowercase().hash(h) } }
impl Inner<'_> { fn text(&self) -> &str { match self { Self::Borrowed(s) => s, Self::Owned(s) => s } } }
impl std::fmt::Debug for Inner<'_> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_fmt(format_args!("{:?}", self.text())) } }
