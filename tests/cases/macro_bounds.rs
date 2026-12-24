//! A macro writes the same items for several types, a trait's block and the type's own, as jiff's
//! bounds: only a literal, or whose constant one names, tells the blocks apart.

pub trait Bounds {
    const WHAT: &'static str;
    const MOST: u64;

    fn describe() -> String;
}

macro_rules! define_bounds {
    ($(($name:ident, $ty:ident, $what:expr, $most:expr)),* $(,)?) => {
        $(
            pub struct $name;

            impl Bounds for $name {
                const WHAT: &'static str = $what;
                const MOST: u64 = $most;

                fn describe() -> String {
                    Self::twice()
                }
            }

            impl $name {
                pub const MOST: u64 = <$name as Bounds>::MOST;

                pub fn twice() -> String {
                    format!("{} {}", <$name as Bounds>::WHAT, Self::MOST * 2)
                }

                pub fn least(n: u64) -> Option<$ty> {
                    if n > Self::MOST { None } else { $ty::try_from(n).ok() }
                }
            }
        )*
    };
}

define_bounds! {
    (Day, u8, "day", 31),
    (Year, u16, "year", 9999),
    (Month, u8, "month", 12),
    (Big, u64, "big", 18000000000),
    (Hour, u8, "hour", 23),
}

#[derive(Debug)]
pub struct Wide(pub u64);

impl TryFrom<u64> for Wide {
    type Error = ();

    fn try_from(n: u64) -> Result<Wide, ()> {
        Ok(Wide(n))
    }
}

define_bounds! {
    (Offset, i16, "offset", 25000),
    (Grid, Wide, "grid", 5),
}

pub fn run() -> String {
    let mut out = [Hour::describe(), Day::describe(), Big::describe(), Month::describe(), Year::describe()].join("; ");
    out.push_str(&format!(" | {:?} {:?} {:?}", Day::least(31), Day::least(32), Month::least(13)));
    out.push_str(&format!(" {:?} {:?} {:?}", Hour::least(24), Year::least(2000), Big::least(17)));
    out.push_str(&format!(" {} {} {:?} {:?}", Grid::describe(), Offset::describe(), Grid::least(5), Offset::least(30000)));
    out
}
