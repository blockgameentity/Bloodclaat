//! A trait whose method takes a generic type of `Self` that is written once per argument, as x509-cert's
//! `Profile::check_serial_number(serial: &SerialNumber<Self>)`, with a default and one that is written.
use std::fmt::Debug;
use std::marker::PhantomData;

trait Profile: PartialEq + Debug + Eq + Clone {
    const NAME: &'static str;
    fn check(serial: &Serial<Self>) -> Result<(), String> {
        if serial.inner.len() > Serial::<Self>::MAX { Err(format!("{} of {}", serial.inner.len(), Self::NAME)) } else { Ok(()) }
    }
    fn plain(n: u32) -> u32 { n + 1 }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Strict;
#[derive(Clone, Debug, PartialEq, Eq)]
struct Raw;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Serial<P: Profile> { inner: Vec<u8>, next: Option<Box<Serial<P>>>, _profile: PhantomData<P> }

impl Profile for Strict { const NAME: &'static str = "strict"; }

impl Profile for Raw {
    const NAME: &'static str = "raw";
    fn check(_serial: &Serial<Self>) -> Result<(), String> { Ok(()) }
    fn plain(n: u32) -> u32 { n + 2 }
}

impl<P: Profile> Serial<P> {
    const MAX: usize = 3;
    fn decode(bytes: &[u8]) -> Result<Self, String> {
        let next = if bytes.len() == 2 { Some(Box::new(Serial { inner: vec![9], next: None, _profile: PhantomData })) } else { None };
        let serial = Self { inner: bytes.to_vec(), next, _profile: PhantomData };
        P::check(&serial)?;
        Ok(serial)
    }
}

fn show<P: Profile>(bytes: &[u8]) -> String {
    match Serial::<P>::decode(bytes) {
        Ok(s) => format!("{:?}/{}/{};", s.inner, s.next.is_some(), P::plain(1)),
        Err(e) => format!("{e};"),
    }
}

pub fn run() -> String {
    show::<Strict>(&[1, 2]) + &show::<Strict>(&[1, 2, 3, 4]) + &show::<Raw>(&[1, 2, 3, 4])
}
