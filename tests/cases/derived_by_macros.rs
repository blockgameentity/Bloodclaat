//! Every derive macro marks its impls `automatically_derived`, not only std's own: an impl of a
//! trait that std does not derive is code like any other.
use std::error::Error;
use std::fmt;
use std::ops::Deref;

trait Describe {
    const KIND: &'static str;
    fn describe(&self) -> String;
    fn made(n: u32) -> Self;
}

#[derive(Debug, Clone, PartialEq)]
struct Port {
    number: u32,
}

#[automatically_derived]
impl Describe for Port {
    const KIND: &'static str = "port";
    fn describe(&self) -> String {
        format!("{} {}", Self::KIND, self.number)
    }
    fn made(n: u32) -> Self {
        Port { number: n + 1 }
    }
}

#[derive(Debug)]
struct Inner;

impl fmt::Display for Inner {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "the cause")
    }
}

impl Error for Inner {}

#[derive(Debug)]
struct Outer {
    from: Inner,
}

#[automatically_derived]
impl fmt::Display for Outer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "it failed")
    }
}

#[automatically_derived]
impl Error for Outer {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.from)
    }
}

struct Name(String);

#[automatically_derived]
impl Deref for Name {
    type Target = String;
    fn deref(&self) -> &String {
        &self.0
    }
}

fn main() {
    let p = Port::made(79);
    println!("{} {} {:?}", p.describe(), Port::KIND, p.clone() == p);
    let e = Outer { from: Inner };
    println!("{e}: {}", e.source().map(|s| s.to_string()).unwrap_or_default());
    println!("{}", Name("web".to_string()).len());
}
