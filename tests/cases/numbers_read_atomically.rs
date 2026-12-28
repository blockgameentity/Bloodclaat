// The parser of names in rustls-pki-types, as std's own of IP addresses: what a closure answers is handed on by a method that goes
// back to where it was if there is nothing, one within another.
trait Helper: Sized { const ZERO: Self; fn checked_mul(&self, other: u32) -> Option<Self>; fn checked_add(&self, other: u32) -> Option<Self>; }
macro_rules! helper { ($($t:ty)*) => { $(impl Helper for $t {
    const ZERO: Self = 0;
    fn checked_mul(&self, other: u32) -> Option<Self> { Self::checked_mul(*self, other.try_into().ok()?) }
    fn checked_add(&self, other: u32) -> Option<Self> { Self::checked_add(*self, other.try_into().ok()?) }
})* } }
helper! { u8 u16 }

#[derive(Debug)]
struct NoAddress(#[allow(dead_code)] u8);
struct Parser<'a> { state: &'a [u8] }
impl<'a> Parser<'a> {
    fn new(input: &'a [u8]) -> Self { Parser { state: input } }
    fn read_atomically<T, F>(&mut self, inner: F) -> Option<T> where F: FnOnce(&mut Parser<'_>) -> Option<T> {
        let state = self.state;
        let result = inner(self);
        if result.is_none() { self.state = state; }
        result
    }
    fn parse_with<T, F>(&mut self, inner: F) -> Result<T, NoAddress> where F: FnOnce(&mut Parser<'_>) -> Option<T> {
        let result = inner(self);
        if self.state.is_empty() { result } else { None }.ok_or(NoAddress(2))
    }
    fn peek_char(&self) -> Option<char> { self.state.first().map(|&b| char::from(b)) }
    fn read_char(&mut self) -> Option<char> { self.state.split_first().map(|(&b, tail)| { self.state = tail; char::from(b) }) }
    #[must_use]
    fn read_given_char(&mut self, target: char) -> Option<()> {
        self.read_atomically(|p| p.read_char().and_then(|c| if c == target { Some(()) } else { None }))
    }
    fn read_number<T: Helper>(&mut self, radix: u32, max_digits: Option<usize>, allow_zero_prefix: bool) -> Option<T> {
        self.read_atomically(move |p| {
            let mut result = T::ZERO;
            let mut digit_count = 0;
            let has_leading_zero = p.peek_char() == Some('0');
            while let Some(digit) = p.read_atomically(|p| p.read_char()?.to_digit(radix)) {
                result = result.checked_mul(radix)?;
                result = result.checked_add(digit)?;
                digit_count += 1;
                if let Some(max_digits) = max_digits { if digit_count > max_digits { return None; } }
            }
            if digit_count == 0 || (!allow_zero_prefix && has_leading_zero && digit_count > 1) { None } else { Some(result) }
        })
    }
    fn read_ipv4(&mut self) -> Option<[u8; 4]> {
        self.read_atomically(|p| {
            let mut groups = [0; 4];
            for (i, slot) in groups.iter_mut().enumerate() { if i > 0 { p.read_given_char('.')?; } *slot = p.read_number(10, Some(3), false)?; }
            Some(groups)
        })
    }
    fn read_pair(&mut self) -> Option<(u16, u16)> {
        self.read_atomically(|p| {
            let first = p.read_number::<u16>(16, Some(4), true)?;
            p.read_given_char(':')?;
            let second = p.read_number::<u16>(16, Some(4), true)?;
            Some((first, second))
        })
    }
}

fn address(text: &str) -> Result<[u8; 4], NoAddress> { Parser::new(text.as_bytes()).parse_with(|p| p.read_ipv4()) }
fn pair(text: &str) -> Result<(u16, u16), NoAddress> { Parser::new(text.as_bytes()).parse_with(|p| p.read_pair()) }

fn main() {
    for text in ["127.0.0.1", "255.255.255.256", "1.2.3", "01.2.3.4", "1.2.3.4x", "", "1..2.3", "0.0.0.0", "1234.1.1.1"] {
        println!("{text}: {:?}", address(text));
    }
    for text in ["ff:10", "ff", "fffff:1", ":1", "1:g"] { println!("{text}: {:?}", pair(text)); }
    let mut parser = Parser::new(b"12:3x");
    println!("{:?}, left {:?}", parser.read_number::<u8>(10, None, true), parser.state);
    println!("{:?}, left {:?}", parser.read_number::<u8>(10, None, true), parser.state);
}
