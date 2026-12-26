//! A part of a text by a range of a type that a trait of the program says how to take, as `url` does: what a struct
//! answers of it borrows from the struct.
use std::ops::{Range, RangeFrom};

trait RangeArg {
    fn slice_of<'a>(&self, s: &'a str) -> &'a str;
}

impl RangeArg for Range<u32> {
    fn slice_of<'a>(&self, s: &'a str) -> &'a str {
        &s[self.start as usize..self.end as usize]
    }
}

impl RangeArg for RangeFrom<u32> {
    fn slice_of<'a>(&self, s: &'a str) -> &'a str {
        &s[self.start as usize..]
    }
}

pub enum Host<S> {
    Domain(S),
    Port(u16),
}

pub struct Url {
    text: String,
    host_end: u32,
    fragment: Option<u32>,
}

impl Url {
    fn slice<R>(&self, range: R) -> &str
    where
        R: RangeArg,
    {
        range.slice_of(&self.text)
    }
    pub fn host_str(&self) -> Option<&str> {
        if self.host_end > 0 { Some(self.slice(0..self.host_end)) } else { None }
    }
    pub fn host(&self) -> Option<Host<&str>> {
        match self.host_end {
            0 => None,
            1 => Some(Host::Port(80)),
            n => Some(Host::Domain(self.slice(0..n))),
        }
    }
    pub fn fragment(&self) -> Option<&str> {
        self.fragment.map(|start| self.slice(start + 1..))
    }
    pub fn take_fragment(&mut self) -> Option<String> {
        self.fragment.take().map(|start| {
            let fragment = self.slice(start + 1..).to_owned();
            self.text.truncate(start as usize);
            fragment
        })
    }
}

fn main() {
    let mut url = Url { text: "host/path#frag".to_string(), host_end: 4, fragment: Some(9) };
    println!("{:?} {:?}", url.host_str(), url.fragment());
    match url.host() {
        Some(Host::Domain(d)) => println!("domain {d}"),
        Some(Host::Port(p)) => println!("port {p}"),
        None => println!("none"),
    }
    println!("{:?} {} {:?}", url.take_fragment(), url.text, url.fragment());
}
