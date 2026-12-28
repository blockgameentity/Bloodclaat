//@ gap: total: parts read one after another off what lends them, kept in one struct
// Parts read off a cursor over bytes that the function itself owns: made again from their addresses, they could outlive them.
pub struct Cursor<'a> {
    left: &'a [u8],
}
impl<'a> Cursor<'a> {
    fn read(&mut self, count: usize) -> Result<&'a [u8], usize> {
        let left = self.left;
        if left.len() < count {
            return Err(count);
        }
        self.left = &left[count..];
        Ok(&left[..count])
    }
}
pub struct State<'a> {
    times: &'a [u8],
    kinds: &'a [u8],
}
fn total(count: u8) -> Result<usize, usize> {
    let data: Vec<u8> = (0..count).collect();
    let mut cursor = Cursor { left: &data };
    let state = State {
        times: cursor.read(2)?,
        kinds: cursor.read(1)?,
    };
    Ok(state.times.len() + state.kinds[0] as usize)
}
fn main() {
    println!("{:?}", total(4));
}
