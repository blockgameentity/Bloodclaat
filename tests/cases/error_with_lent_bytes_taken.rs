//! An error with a `&'static [u8]` in a type that may lend, as webpki's `RequiredEkuNotFoundContext` with its `KeyUsage`,
//! behind a `dyn Error` that is put into an `Option` and taken out: the enum keeps the bytes as its own.
use std::error::Error;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input<'a> {
    value: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Purpose<'a> {
    oid: Input<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extended {
    Required(Purpose<'static>),
    IfPresent(Purpose<'static>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usage {
    inner: Extended,
}

impl Usage {
    const fn server() -> Self {
        Usage { inner: Extended::Required(Purpose { oid: Input { value: &[43, 6, 1] } }) }
    }
    fn of(oid: &'static [u8]) -> Self {
        Usage { inner: Extended::IfPresent(Purpose { oid: Input { value: oid } }) }
    }
    fn allows(&self, asked: Purpose<'_>) -> bool {
        match self.inner {
            Extended::Required(own) => own == asked,
            Extended::IfPresent(own) => own.oid.value.is_empty() || own == asked,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotFound {
    required: Usage,
    present: Vec<Vec<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CertError {
    Expired { days: u32 },
    Purpose(NotFound),
}

impl fmt::Display for CertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CertError::Expired { days } => write!(f, "expired {days} days ago"),
            CertError::Purpose(context) => write!(f, "{:?} is not among {:?}", context.required, context.present),
        }
    }
}

impl Error for CertError {}

struct Connection {
    failed: Option<Box<dyn Error + Send + Sync>>,
}

impl Connection {
    fn check(&mut self, usage: Usage, asked: &[u8]) {
        if !usage.allows(Purpose { oid: Input { value: asked } }) {
            let present = vec![asked.iter().map(|b| *b as usize).collect()];
            self.failed = Some(Box::new(CertError::Purpose(NotFound { required: usage, present })));
        }
    }
    fn take_error(&mut self) -> Option<Box<dyn Error + Send + Sync>> {
        self.failed.take()
    }
}

fn main() {
    let mut connection = Connection { failed: None };
    connection.check(Usage::server(), &[43, 6, 1]);
    println!("{}", connection.take_error().is_none());
    let asked = vec![43, 6, 2];
    connection.check(Usage::server(), &asked);
    let failed = connection.take_error().unwrap();
    println!("{failed}");
    println!("{}", connection.take_error().is_none());
    connection.check(Usage::of(&[7]), &asked);
    println!("{}", connection.take_error().map_or(String::new(), |e| e.to_string()));
    connection.failed = Some(Box::new(CertError::Expired { days: 3 }));
    println!("{}", connection.take_error().unwrap());
}
