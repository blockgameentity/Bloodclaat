use std::borrow::Cow;

struct Packed<'a> {
    data: &'a [u8],
}

impl<'a> Packed<'a> {
    fn unpack(&self) -> Result<Cow<'a, [u8]>, String> {
        Ok(Cow::Borrowed(self.data))
    }
    fn data(&self) -> Result<&'a [u8], String> {
        Ok(self.data)
    }
    fn collected(&self) -> Result<Cow<'a, [u8]>, String> {
        self.data().map(Cow::Borrowed)
    }
}

pub fn run() -> String {
    let bytes = vec![1u8, 2, 3];
    let p = Packed { data: &bytes };
    format!("{:?} {:?}", p.unpack(), p.collected())
}
