// A generic reader of bytes that answers a reference is a stub, and Blood has no `T` in those
// bytes to view: its callers keep the header by value, and what is translated has to check.
//@ gap: size_of of T
trait Pod: Copy {}

#[derive(Clone, Copy)]
struct Header {
    kind: u32,
}
impl Pod for Header {}

trait ReadRef<'a>: Copy {
    fn read_at<T: Pod>(self, offset: u64) -> Result<&'a T, ()>;
}

impl<'a> ReadRef<'a> for &'a [u8] {
    fn read_at<T: Pod>(self, offset: u64) -> Result<&'a T, ()> {
        let _size = std::mem::size_of::<T>();
        let _from = offset;
        Err(())
    }
}

fn from_bytes<'a, T: Pod>(data: &'a [u8]) -> Result<(&'a T, &'a [u8]), ()> {
    let _size = std::mem::size_of::<T>();
    let _rest = data;
    Err(())
}

impl Header {
    fn parse<'a>(data: &'a [u8]) -> Result<&'a Header, &'static str> {
        let header = data.read_at::<Header>(0).map_err(|_| "no header")?;
        Ok(header)
    }

    fn head<'a>(data: &'a [u8]) -> Result<(&'a Header, usize), &'static str> {
        let (header, rest) = from_bytes::<Header>(data).map_err(|_| "no head")?;
        Ok((header, rest.len()))
    }
}

fn main() {
    let data = [0u8; 8];
    match Header::parse(&data) {
        Ok(h) => println!("{}", h.kind),
        Err(why) => println!("{why}"),
    }
    match Header::head(&data) {
        Ok((h, n)) => println!("{} {n}", h.kind),
        Err(why) => println!("{why}"),
    }
}
