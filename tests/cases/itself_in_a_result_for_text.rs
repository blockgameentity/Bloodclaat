//! A trait that answers `Result<&Self, E>` out of bytes, for `str` and for lists, as zerovec's `VarULE::parse_bytes`, with
//! a default body and nothing in any impl that would make a function of the method.
#[derive(Debug, PartialEq)]
struct Bad(usize);

trait Read {
    fn check(bytes: &[u8]) -> Result<(), Bad>;
    /// # Safety
    /// The bytes are what `check` takes.
    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &Self;

    fn parse(bytes: &[u8]) -> Result<&Self, Bad> {
        Self::check(bytes)?;
        Ok(unsafe { Self::from_bytes_unchecked(bytes) })
    }

    fn first(bytes: &[u8]) -> Option<&Self> {
        Self::parse(bytes).ok()
    }
}

impl Read for str {
    fn check(bytes: &[u8]) -> Result<(), Bad> {
        std::str::from_utf8(bytes).map_err(|e| Bad(e.valid_up_to()))?;
        Ok(())
    }

    fn parse(bytes: &[u8]) -> Result<&Self, Bad> {
        std::str::from_utf8(bytes).map_err(|e| Bad(e.valid_up_to()))
    }

    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &Self {
        std::str::from_utf8_unchecked(bytes)
    }
}

impl Read for [u8] {
    fn check(bytes: &[u8]) -> Result<(), Bad> {
        if bytes.len() > 4 {
            return Err(Bad(4));
        }
        Ok(())
    }

    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &Self {
        bytes
    }
}

#[derive(Debug)]
enum Outer {
    Values(Bad),
}

fn all_good<T: Read + ?Sized>(parts: &[Vec<u8>]) -> Result<usize, Outer> {
    let mut n = 0;
    for p in parts {
        T::parse(p).map_err(Outer::Values)?;
        n += 1;
    }
    Ok(n)
}

fn main() {
    let good = "naïve".as_bytes().to_vec();
    let bad = vec![b'a', 0xff];
    println!("{:?} {:?}", <str as Read>::parse(&good), <str as Read>::parse(&bad));
    println!("{:?} {:?}", <[u8] as Read>::parse(&good), <[u8] as Read>::parse(&bad));
    println!("{:?} {:?}", <str as Read>::first(&good), <[u8] as Read>::first(&bad));
    println!("{}", unsafe { <str as Read>::from_bytes_unchecked(&good[..4]) });
    let parts = [good, bad];
    println!("{:?} {:?}", all_good::<str>(&parts), all_good::<[u8]>(&parts[1..]));
}
