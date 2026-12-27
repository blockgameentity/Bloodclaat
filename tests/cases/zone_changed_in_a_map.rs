// A generic value read as one zone and turned into another inside `map`: chrono's `from_str` of `DateTime<Utc>`.
use std::fmt::Debug;
use std::str::FromStr;

trait Zone: Sized + Clone {
    type Offset: Off;
    fn offset(&self) -> Self::Offset;
    fn at(&self, secs: i64) -> Moment<Self> {
        Moment { secs, offset: self.offset() }
    }
}

trait Off: Sized + Clone + Debug {
    fn ahead(&self) -> i64;
}

#[derive(Clone, Copy, Debug)]
struct Utc;
#[derive(Clone, Copy, Debug)]
struct Fixed(i64);

impl Off for Utc {
    fn ahead(&self) -> i64 {
        0
    }
}
impl Off for Fixed {
    fn ahead(&self) -> i64 {
        self.0
    }
}
impl Zone for Utc {
    type Offset = Utc;
    fn offset(&self) -> Utc {
        Utc
    }
}
impl Zone for Fixed {
    type Offset = Fixed;
    fn offset(&self) -> Fixed {
        *self
    }
}

struct Moment<Z: Zone> {
    secs: i64,
    offset: Z::Offset,
}

impl<Z: Zone> Moment<Z> {
    fn with_zone<T: Zone>(&self, zone: &T) -> Moment<T> {
        zone.at(self.secs)
    }
    fn local(&self) -> i64 {
        self.secs + self.offset.ahead()
    }
}

impl FromStr for Moment<Fixed> {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let (secs, ahead) = s.split_once('+').ok_or("no zone")?;
        let secs: i64 = secs.parse().map_err(|_| "bad number")?;
        let ahead: i64 = ahead.parse().map_err(|_| "bad zone")?;
        Ok(Moment { secs: secs - ahead, offset: Fixed(ahead) })
    }
}

impl FromStr for Moment<Utc> {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        s.parse::<Moment<Fixed>>().map(|m| m.with_zone(&Utc))
    }
}

fn main() {
    for s in ["100+20", "100", "x+1"] {
        match s.parse::<Moment<Utc>>() {
            Ok(m) => println!("{} {} {:?}", m.secs, m.local(), m.offset),
            Err(e) => println!("{e}"),
        }
    }
    let fixed: Moment<Fixed> = "7+3".parse().unwrap();
    println!("{} {}", fixed.secs, fixed.local());
}
