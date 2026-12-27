#[derive(Debug, Clone, PartialEq)]
pub enum Error { Bad, Expired { time: u32 }, Other(String) }
pub fn check(n: u32) -> Result<u32, Error> { match n { 0 => Err(Error::Bad), 1 => Err(Error::Expired { time: 9 }), 2 => Err(Error::Other("odd".into())), n => Ok(n) } }
