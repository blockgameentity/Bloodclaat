// Range types whose bounds are computed, as `time` declares its own over `deranged`: rustdoc writes
// `{ _ }` for them in fields, in signatures, and in what a trait declares.
use bounds::{Option_ri8, RangedI8, ri8};

const LEAST: i8 = -9;

struct Hour;
#[derive(Clone, Copy)]
struct Day;

trait Per<T> {
    const VALUE: i8;
}
impl Per<Day> for Hour {
    const VALUE: i8 = 24;
}

impl Hour {
    const fn per<T: Copy>(_larger: T) -> i8
    where
        Self: Per<T>,
    {
        <Self as Per<T>>::VALUE
    }
}

type Hours = ri8<0, { Hour::per(Day) - 1 }>;
type Back = RangedI8<{ -Hour::per(Day) + 1 }, { LEAST }>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Time {
    hour: Hours,
    back: Back,
}

#[derive(Clone, Copy, Debug)]
struct Parsed {
    hour: Option_ri8<0, { Hour::per(Day) - 1 }>,
}

trait Provider {
    fn hour(self) -> Hours;
    fn unset(self) -> Option<Back>
    where
        Self: Sized,
    {
        None
    }
}

impl Provider for Time {
    fn hour(self) -> Hours {
        self.hour
    }
    fn unset(self) -> Option<Back> {
        Some(self.back)
    }
}

impl Time {
    const fn from_parts(hour: Hours, back: Back) -> Self {
        Self { hour, back }
    }
    const fn as_parts(self) -> (Hours, Back) {
        (self.hour, self.back)
    }
}

fn later(hour: Hours) -> Option<Hours> {
    Hours::new(hour.get() + 1)
}

fn show(of: impl Provider + Copy) -> String {
    format!("{} {:?}", of.hour().get(), of.unset())
}

fn main() {
    let t = Time::from_parts(Hours::new(22).unwrap(), Back::new(-12).unwrap());
    println!("{:?} {:?}", t, t.as_parts());
    println!("{}", show(t));
    let next = later(t.hour);
    println!("{:?} {:?}", next, next.and_then(later));
    println!("{:?} {:?}", Back::new(-24).is_none(), Back::new(-8).is_none());
    let p = Parsed { hour: Option_ri8::some(t.hour) };
    println!("{:?} {:?}", p.hour.get(), t < Time { hour: next.unwrap(), ..t });
    let s = span::Span::of(-24).unwrap().halved();
    println!("{:?} {} {:?} {}", s, s.hours().get(), s.parts.map(|h| h.neg()), span::Span::of(25).is_none());
}

mod span {
    use super::{Day, Hour, ri8};

    type Whole = ri8<{ -Hour::per(Day) }, { Hour::per(Day) }>;

    // Named by its path in the crate, not by its name alone.
    #[derive(Clone, Copy, Debug)]
    pub struct Span {
        hours: Whole,
        pub parts: Option<Whole>,
    }

    impl Span {
        pub fn of(hours: i8) -> Option<Span> {
            let hours = Whole::new(hours)?;
            Some(Span { hours, parts: None })
        }
        pub fn hours(self) -> Whole {
            self.hours
        }
        pub fn halved(self) -> Span {
            Span { parts: Whole::new(self.hours.get() / 2), ..self }
        }
    }
}
