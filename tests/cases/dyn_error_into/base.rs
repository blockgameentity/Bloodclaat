//! A constructor that takes anything that makes a boxed error, as reqwest's `Error::new`.

use std::error::Error as StdError;
use std::fmt;

pub type BoxError = Box<dyn StdError + Send + Sync>;

#[derive(Debug)]
enum Kind {
    Builder,
    Status(u16),
}

struct Inner {
    kind: Kind,
    source: Option<BoxError>,
    url: Option<String>,
}

pub struct Error {
    inner: Box<Inner>,
}

impl Error {
    fn new<E: Into<BoxError>>(kind: Kind, source: Option<E>) -> Error {
        Error { inner: Box::new(Inner { kind, source: source.map(Into::into), url: None }) }
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut builder = f.debug_struct("reqwest::Error");
        builder.field("kind", &self.inner.kind);
        if let Some(ref url) = self.inner.url {
            builder.field("url", &url);
        }
        if let Some(ref source) = self.inner.source {
            builder.field("source", source);
        }
        builder.finish()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.inner.kind {
            Kind::Builder => f.write_str("builder error"),
            Kind::Status(code) => write!(f, "status {code}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.inner.source.as_ref().map(|e| &**e as _)
    }
}

pub fn builder(why: &str) -> Error {
    Error::new(Kind::Builder, Some(why.to_string()))
}

pub fn status(code: u16) -> Error {
    Error::new(Kind::Status(code), None::<Error>)
}
