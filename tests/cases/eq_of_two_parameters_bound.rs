//! `impl<S, T> PartialEq<Host<T>> for Host<S> where S: PartialEq<T>`, as url's `Host`: what an `Option`
//! of it, a derive and `==` of two kinds of text ask.
use std::net::Ipv4Addr;

#[derive(Clone, Debug, Eq)]
pub enum Host<S = String> {
    Domain(S),
    Ipv4(Ipv4Addr),
}

impl<S, T> PartialEq<Host<T>> for Host<S>
where
    S: PartialEq<T>,
{
    fn eq(&self, other: &Host<T>) -> bool {
        match (self, other) {
            (Self::Domain(a), Host::Domain(b)) => a == b,
            (Self::Ipv4(a), Host::Ipv4(b)) => a == b,
            (_, _) => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    Opaque(usize),
    Tuple(String, Host<String>, u16),
}

pub struct Url {
    text: String,
    domain: bool,
}

impl Url {
    pub fn host(&self) -> Option<Host<&str>> {
        if self.text.is_empty() {
            None
        } else if self.domain {
            Some(Host::Domain(&self.text[1..]))
        } else {
            Some(Host::Ipv4(Ipv4Addr::LOCALHOST))
        }
    }
    pub fn takes_port(&self) -> bool {
        !(self.host().is_none() || self.host() == Some(Host::Domain("")))
    }
    pub fn same_host(&self, other: &Url) -> bool {
        self.host() == other.host()
    }
}

fn main() {
    let named = Url { text: "/example".to_string(), domain: true };
    let bare = Url { text: "/".to_string(), domain: true };
    let number = Url { text: "1".to_string(), domain: false };
    println!("{} {} {}", named.takes_port(), bare.takes_port(), number.takes_port());
    println!("{} {} {}", named.same_host(&bare), named.same_host(&named), number.same_host(&named));
    let a = Origin::Tuple("http".to_string(), Host::Domain("a".to_string()), 80);
    let b = Origin::Tuple("http".to_string(), Host::Domain("b".to_string()), 80);
    println!("{} {} {}", a == a.clone(), a == b, a == Origin::Opaque(1));
    println!("{}", Host::Domain("a".to_string()) == Host::Domain("a"));
}
