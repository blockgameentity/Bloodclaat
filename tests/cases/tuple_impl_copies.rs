// Impls of a program trait for tuples, arrays and slices whose methods call a method on their
// element type that needs effects: each is copied per element type.
use std::sync::atomic::{AtomicU64, Ordering};

static BYTES: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
struct Short(usize);

trait Parse: Sized {
    fn parse(remaining: &[u8]) -> Result<(Self, &[u8]), Short>;
}

impl Parse for u8 {
    fn parse(value: &[u8]) -> Result<(Self, &[u8]), Short> {
        BYTES.fetch_add(1, Ordering::SeqCst);
        match value.first() {
            Some(&b) => Ok((b, &value[1..])),
            None => Err(Short(value.len())),
        }
    }
}

impl Parse for u16 {
    fn parse(value: &[u8]) -> Result<(Self, &[u8]), Short> {
        if value.len() < 2 {
            return Err(Short(value.len()));
        }
        Ok((u16::from_le_bytes([value[0], value[1]]), &value[2..]))
    }
}

macro_rules! tuple_parse {
    ($($name:ident)*) => {
        impl<$($name: Parse),*> Parse for ($($name,)*) {
            #[allow(non_snake_case)]
            fn parse(remaining: &[u8]) -> Result<(Self, &[u8]), Short> {
                $(let ($name, remaining) = $name::parse(remaining)?;)*
                Ok((($($name,)*), remaining))
            }
        }
    };
}
tuple_parse!(A);
tuple_parse!(A B);
tuple_parse!(A B C);

impl<T: Parse> Parse for [T; 2] {
    fn parse(remaining: &[u8]) -> Result<(Self, &[u8]), Short> {
        let (a, remaining) = T::parse(remaining)?;
        let (b, remaining) = T::parse(remaining)?;
        Ok(([a, b], remaining))
    }
}

fn pick<T: Which>(at: &[u8]) -> String {
    T::which(at)
}

trait Total {
    fn total(&self) -> u64;
    fn double(&self) -> u64;
}

impl Total for u8 {
    fn total(&self) -> u64 {
        BYTES.fetch_add(1, Ordering::SeqCst);
        *self as u64
    }
    fn double(&self) -> u64 {
        2
    }
}

impl<A: Total, B: Total> Total for (A, B) {
    fn total(&self) -> u64 {
        self.0.total() + 10 * self.1.total()
    }
    // A call on `Self` itself, which needs what `total` does.
    fn double(&self) -> u64 {
        self.total() * 2
    }
}

impl<T: Total> Total for [T] {
    fn total(&self) -> u64 {
        let mut sum = 0;
        for t in self {
            sum = sum * 10 + t.total();
        }
        sum
    }
    fn double(&self) -> u64 {
        self.total() * 2
    }
}

// Blood has `NonZeroU64` as the `u64`: the Rust type chooses among the two impls and their copies.
trait Which {
    fn which(at: &[u8]) -> String;
}

impl Which for u64 {
    fn which(at: &[u8]) -> String {
        BYTES.fetch_add(100, Ordering::SeqCst);
        format!("u64 {}", at.len())
    }
}

impl Which for std::num::NonZeroU64 {
    fn which(at: &[u8]) -> String {
        BYTES.fetch_add(1000, Ordering::SeqCst);
        format!("nonzero {}", at.len())
    }
}

impl<A: Which> Which for (A, u8) {
    fn which(at: &[u8]) -> String {
        A::which(&at[1..])
    }
}

// A tuple of the function's own parameters.
fn both<A: Total, B: Total>(a: A, b: B) -> u64 {
    (a, b).total()
}

fn read<T: Parse>(data: &[u8]) -> Result<(T, &[u8]), Short> {
    T::parse(data)
}

macro_rules! show {
    ($got:expr) => {
        match $got {
            Ok((v, rest)) => format!("{v:?} {rest:?};"),
            Err(e) => format!("{e:?};"),
        }
    };
}

pub fn run() -> String {
    let data = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let mut out = String::new();
    let (pair, rest) = <(u8, u16)>::parse(&data).unwrap();
    out += &format!("{pair:?} {rest:?};");
    out += &show!(read::<(u16, u16)>(&data));
    out += &show!(read::<(u8, u16, u8)>(&data));
    out += &show!(read::<(u16,)>(&data));
    out += &show!(read::<((u8, u8), u16)>(&data));
    out += &show!(read::<[u16; 2]>(&data));
    // The second element is cut off: an early Err, with what was left there.
    out += &show!(read::<(u16, u16)>(&data[..3]));
    out += &show!(read::<[u16; 2]>(&data[..1]));
    out += &<(u64, u8)>::which(&data);
    out += &<(std::num::NonZeroU64, u8)>::which(&data[1..]);
    out += &pick::<std::num::NonZeroU64>(&data[2..]);
    out += &pick::<u64>(&data[3..]);
    let list = [(1u8, 2u8), (3, 4)];
    out += &format!("{} {};", (5u8, 6u8).total(), list[..].total());
    out += &format!("{} {} {};", (5u8, 6u8).double(), list[..].double(), both(7u8, 8u8));
    format!("{out} {}", BYTES.load(Ordering::SeqCst))
}
