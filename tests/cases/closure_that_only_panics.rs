// What stands in for an error that cannot be is of the type it stands in for, as ring asks of a part it has cut itself.
#[derive(Debug)]
pub struct TooLong {
    pub len: usize,
}

pub struct Part<'a, T> {
    of: &'a mut [T],
    from: usize,
}

impl<'a, T: Copy> Part<'a, T> {
    pub fn new(of: &'a mut [T], from: usize) -> Result<Self, TooLong> {
        if from > of.len() { Err(TooLong { len: of.len() }) } else { Ok(Part { of, from }) }
    }
    pub fn len(&self) -> usize {
        self.of.len() - self.from
    }
}

fn fill(all: &mut [u8], cut: usize) -> Result<usize, TooLong> {
    let whole = Part::new(&mut all[..cut], 1).unwrap_or_else(|TooLong { .. }| unreachable!());
    let first = whole.len();
    whole.of[0] = 7;
    let rest = Part::new(&mut all[cut..], 0).unwrap_or_else(|TooLong { .. }| unreachable!());
    rest.of[0] = 9;
    Ok(first * 10 + rest.len())
}

pub fn run() -> String {
    let mut all = [1u8, 2, 3, 4, 5];
    let n = fill(&mut all, 3).map_err(|e| e.len);
    format!("{n:?} {all:?}")
}
