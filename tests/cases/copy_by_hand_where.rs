//! A generic struct whose `Copy` is written by hand with a `where` on an associated type, as
//! `chrono::DateTime`'s is: given away twice, kept and read again.
trait Zone: Sized + Clone {
    type Offset: Clone + std::fmt::Debug;
    fn offset(&self) -> Self::Offset;
}

#[derive(Clone, Copy, Debug)]
struct Utc;

impl Zone for Utc {
    type Offset = Utc;
    fn offset(&self) -> Utc {
        Utc
    }
}

#[derive(Clone)]
struct Time<Z: Zone> {
    secs: i64,
    offset: Z::Offset,
}

impl<Z: Zone> Copy for Time<Z> where <Z as Zone>::Offset: Copy {}

impl<Z: Zone> Time<Z> {
    fn at(zone: &Z, secs: i64) -> Time<Z> {
        Time { secs, offset: zone.offset() }
    }
    fn later(self, by: i64) -> Time<Z> {
        Time { secs: self.secs + by, offset: self.offset.clone() }
    }
    fn in_zone(&self, _zone: &Utc) -> Time<Utc> {
        Time { secs: self.secs, offset: Utc }
    }
}

impl<Z: Zone> std::ops::Sub<Time<Z>> for Time<Z> {
    type Output = i64;
    fn sub(self, other: Time<Z>) -> i64 {
        self.secs - other.secs
    }
}

impl<Z: Zone> std::ops::Add<i64> for Time<Z> {
    type Output = Time<Z>;
    fn add(self, by: i64) -> Time<Z> {
        self.later(by)
    }
}

struct Year {
    from: Time<Utc>,
    to: Time<Utc>,
}

fn count(from: Time<Utc>, to: Time<Utc>) -> i64 {
    let mut n = 0;
    let mut at = from;
    while at.secs < to.secs {
        n += 1;
        at = from.later(n * 100);
    }
    n
}

fn years(from: Time<Utc>, to: Time<Utc>) -> Vec<Year> {
    let n = count(from, to);
    let first = from.in_zone(&Utc).secs;
    let mut all = Vec::new();
    let mut start = from;
    for k in 1..=n {
        let end = if k == n { to } else { Time::at(&Utc, first + k * 100) };
        all.push(Year { from: start, to: end });
        start = end;
    }
    all
}

fn length(y: &Year, now: Time<Utc>) -> (i64, i64) {
    let after = y.to + 60;
    (y.to - y.from, (after - now).max((now + 1) - now))
}

fn main() {
    for y in years(Time::at(&Utc, 5), Time::at(&Utc, 250)) {
        println!("{} {} {:?}", y.from.secs, y.to.secs, y.to.offset);
        println!("{:?}", length(&y, y.from));
    }
    let now = Time::at(&Utc, 7);
    let maybe = Some(now);
    let kept = [now, now.later(1)];
    println!("{} {} {}", now.secs, maybe.map(|t| t.secs).unwrap_or(0), kept[1].secs);
}
