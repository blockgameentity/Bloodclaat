// An `Option<&mut T>` opened by a match whose other arm returns, and written through in calls, as webpki's name constraints.
#[derive(Debug, Clone)]
pub struct Reader { input: Vec<u8>, at: usize }
impl Reader {
    pub fn new(input: &[u8]) -> Self { Reader { input: input.to_vec(), at: 0 } }
    pub fn read_byte(&mut self) -> Result<u8, String> { let b = *self.input.get(self.at).ok_or("end")?; self.at += 1; Ok(b) }
}
fn sum(inner: &mut Reader, tag: u8) -> Result<Option<u32>, String> {
    if inner.input.get(inner.at) != Some(&tag) { return Ok(None); }
    inner.read_byte()?;
    Ok(Some(inner.read_byte()? as u32 + inner.read_byte()? as u32))
}
fn names(constraints: Option<&mut Reader>, spent: &mut u32) -> Result<u32, String> {
    let constraints = match constraints { Some(input) => input, None => return Ok(0) };
    let permitted = sum(constraints, 0xa0)?;
    let excluded = sum(constraints, 0xa1)?;
    *spent += 1;
    Ok(permitted.unwrap_or(0) * 10 + excluded.unwrap_or(0))
}
pub fn run() -> String {
    let mut out = String::new();
    let mut spent = 0;
    for bytes in [&[0xa0, 2, 5, 0xa1, 1, 8][..], &[0xa1, 1, 7], &[0xa0, 9], &[]] {
        let mut r = Reader::new(bytes);
        out += &format!("{:?} {} ", names(Some(&mut r), &mut spent), r.at);
    }
    format!("{out}{:?} {spent}", names(None, &mut spent))
}
