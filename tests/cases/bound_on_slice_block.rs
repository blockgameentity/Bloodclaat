//! A trait that hands back views, implemented for `&[u8]`: asked of a type parameter, and called
//! directly on the same bytes.
trait ReadRef<'a>: Clone + Copy {
    fn size(self) -> Result<u64, ()>;
    fn at(self, offset: u64, size: u64) -> Result<&'a [u8], ()>;
    fn take(self, offset: &mut u64, size: u64) -> Result<&'a [u8], ()> {
        let bytes = self.at(*offset, size)?;
        *offset = offset.wrapping_add(size);
        Ok(bytes)
    }
}

impl<'a> ReadRef<'a> for &'a [u8] {
    fn size(self) -> Result<u64, ()> {
        self.len().try_into().map_err(|_| ())
    }
    fn at(self, offset: u64, size: u64) -> Result<&'a [u8], ()> {
        let offset: usize = offset.try_into().map_err(|_| ())?;
        let size: usize = size.try_into().map_err(|_| ())?;
        self.get(offset..).ok_or(())?.get(..size).ok_or(())
    }
}

fn parse<'a, R: ReadRef<'a>>(data: R, start: u64) -> String {
    let mut offset = start;
    let head = data.take(&mut offset, 2).unwrap_or_default();
    let next = data.at(offset, 1).unwrap_or_default();
    format!("{head:?} {next:?} {offset} {}", data.size().unwrap_or(0))
}

pub fn run() -> String {
    let bytes = [1u8, 2, 3, 4];
    let data: &[u8] = &bytes[..];
    let mut out = String::new();
    for start in 0..2u64 {
        let mut offset = start;
        let direct = data.take(&mut offset, 2).unwrap_or_default();
        out += &format!("{} {direct:?} {:?} {offset};", parse(data, start), data.at(0, 2));
    }
    out + &parse(data, 0)
}
