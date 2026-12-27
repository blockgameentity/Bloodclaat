// A module named as a crate it uses, which imports a type named as one of that crate's, as rustls' webpki.
mod error {
    #[derive(Debug, Clone, PartialEq)]
    pub enum Error { Encoding, Late(u32), General(String) }
}

mod pki {
    use crate::error::Error;
    pub mod verify {
        use super::pki_error;
        use crate::error::Error;
        pub fn verify(n: u32) -> Result<u32, Error> { pki::check(n).map_err(pki_error) }
        pub fn twice(n: u32) -> Result<u32, Error> { let a = pki::check(n).map_err(pki_error)?; match pki::check(a - 3) { Ok(b) => Ok(a + b), Err(e) => Err(pki_error(e)) } }
    }
    fn pki_error(error: pki::Error) -> Error {
        use pki::Error::*;
        match error { Bad => Error::Encoding, Expired { time } => Error::Late(time), Other(s) => Error::General(s) }
    }
}

pub fn run() -> String {
    let all: Vec<_> = (0..5).map(pki::verify::verify).collect();
    format!("{all:?} {:?} {:?} {:?}", pki::verify::twice(3), pki::verify::twice(4), pki::verify::twice(9))
}
