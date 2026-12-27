//@ gap: a `&mut` in a tuple that `From` takes
// `InOut::from((&input, &mut output))`: the pair would hold a copy of what is written.
pub struct Both<'a, T> {
    from: &'a T,
    to: *mut T,
}

impl<'a, T> From<(&'a T, &'a mut T)> for Both<'a, T> {
    fn from((from, to): (&'a T, &'a mut T)) -> Self {
        Both { from, to: to as *mut T }
    }
}

pub fn run() -> String {
    let from = vec![1u8, 2];
    let mut to = vec![0u8, 0];
    let both = Both::from((&from, &mut to));
    unsafe { *both.to = both.from.clone() };
    format!("{:?}", to)
}
