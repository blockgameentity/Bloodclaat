//! Bits taken from a reader into the counters that the closure writes, as miniz_oxide's `read_bits`.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Action {
    None,
    Jump(u8),
    End(u8),
}
pub struct Input<'a> {
    of: &'a [u8],
}
impl<'a> Input<'a> {
    fn read_byte(&mut self) -> Option<u8> {
        let (b, rest) = self.of.split_first()?;
        self.of = rest;
        Some(*b)
    }
}
pub struct Vars {
    bits: u64,
    n: u32,
    last: u8,
}
fn end(flags: u32) -> Action {
    Action::End(if flags & 1 != 0 { 1 } else { 2 })
}
fn read_byte<F>(input: &mut Input, flags: u32, f: F) -> Action
where
    F: FnOnce(u8) -> Action,
{
    match input.read_byte() {
        None => end(flags),
        Some(byte) => f(byte),
    }
}
fn read_bits<F>(l: &mut Vars, amount: u32, input: &mut Input, flags: u32, f: F) -> Action
where
    F: FnOnce(&mut Vars, u64) -> Action,
{
    while l.n < amount {
        let action = read_byte(input, flags, |byte| {
            l.bits |= u64::from(byte) << l.n;
            l.n += 8;
            Action::None
        });
        if !matches!(action, Action::None) {
            return action;
        }
    }
    let bits = l.bits & ((1 << amount) - 1);
    l.bits >>= amount;
    l.n -= amount;
    f(l, bits)
}
pub fn run() -> String {
    let data = vec![0b1010_0110u8, 0b0000_1111];
    let mut input = Input { of: &data };
    let mut l = Vars {
        bits: 0,
        n: 0,
        last: 0,
    };
    let mut out = Vec::new();
    for amount in [3, 7, 4, 9] {
        out.push(read_bits(&mut l, amount, &mut input, amount, |l, bits| {
            l.last = bits as u8;
            Action::Jump(bits as u8)
        }));
    }
    format!("{out:?} {} {}", l.last, l.n)
}
