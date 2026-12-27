// Impl blocks that a macro writes for several types with nothing in their signatures that tells them
// apart: where the bodies are one code, any is right; where they differ, the code says which is whose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Padding { Zero, Space }

pub trait Tagged {
    const TAG: u8;
    const NAME: &'static str;
    fn check(bytes: &[u8]) -> Result<usize, String>;
}

macro_rules! texts {
    ($type:ty) => { texts!($type,); };
    ($type:ty, $($li:lifetime)?) => {
        impl<$($li),*> Tagged for $type {
            const TAG: u8 = 22;
            const NAME: &'static str = "text";
            fn check(bytes: &[u8]) -> Result<usize, String> {
                match bytes {
                    [] => Err("nothing".to_string()),
                    [first, ..] if *first == 22 => Ok(bytes.len()),
                    _ => Err(format!("{} bytes", bytes.len())),
                }
            }
        }
    };
}

pub struct Lent<'a> { pub inner: &'a str }
pub struct Held { pub inner: String }
pub struct Short(pub u8);

texts!(Lent<'a>, 'a);
texts!(Held);
texts!(Short);

macro_rules! defaults {
    ($($type:ident => $made:expr;)*) => {$(
        impl $type {
            pub const fn default() -> Self { $made }
        }
        impl Default for $type {
            fn default() -> Self { $made }
        }
    )*};
}

#[derive(Debug)]
pub struct Day { pub padding: Padding }
#[derive(Debug)]
pub struct Month { pub padding: Padding, pub long: bool }

defaults! {
    Day => Self { padding: Padding::Zero };
    Month => Self { padding: Padding::Space, long: true };
}

fn made<T: Default>() -> T { T::default() }

pub fn run() -> String {
    let lent = Lent { inner: "a" };
    let held = Held { inner: "bc".to_string() };
    let mut out = format!("{} {} {}\n", lent.inner, held.inner, Short(3).0);
    out.push_str(&format!("{} {} {}\n", <Lent as Tagged>::TAG, Held::TAG as u32 + 1, Short::NAME));
    out.push_str(&format!("{:?} {:?} {:?}\n", <Lent as Tagged>::check(b""), Held::check(&[22, 1]), Short::check(&[1])));
    out.push_str(&format!("{:?} {:?} {:?} {:?}\n", Day::default(), made::<Day>(), Month::default(), made::<Month>()));
    out
}
