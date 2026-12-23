//! A generic trait implemented more than once for what Blood has as one type, and for references.
trait Raise<Rhs> {
    type Output;
    fn raise(self, rhs: Rhs) -> Self::Output;
}

impl Raise<u8> for u64 {
    type Output = u64;
    fn raise(self, rhs: u8) -> u64 {
        self.wrapping_pow(rhs as u32)
    }
}

impl<'a> Raise<&'a u8> for u64 {
    type Output = u64;
    fn raise(self, rhs: &'a u8) -> u64 {
        Raise::raise(self, *rhs)
    }
}

impl Raise<u16> for u64 {
    type Output = (u64, u16);
    fn raise(self, rhs: u16) -> (u64, u16) {
        (self.wrapping_pow(rhs as u32), rhs)
    }
}

impl<'a> Raise<u8> for &'a u64 {
    type Output = u64;
    fn raise(self, rhs: u8) -> u64 {
        Raise::raise(*self, rhs) + 1
    }
}

impl<'a, 'b> Raise<&'b u8> for &'a u64 {
    type Output = u64;
    fn raise(self, rhs: &'b u8) -> u64 {
        Raise::raise(*self, *rhs) + 2
    }
}

fn main() {
    let base = 3u64;
    let (two, wide) = (2u8, 3u16);
    println!("{}", Raise::raise(base, two));
    println!("{}", Raise::raise(base, &two));
    println!("{:?}", Raise::raise(base, wide));
    println!("{}", base.raise(wide).0);
    println!("{}", Raise::raise(&base, two));
    println!("{}", (&base).raise(&two));
}
