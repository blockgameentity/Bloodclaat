// A trait of a generic type whose methods need what only the types given say, asked by generic functions over the same
// parameter: chrono's `years_since` and `duration_round` of a `DateTime<Tz>`.
trait Zone: Clone {
    fn shift(&self, at: i64) -> i64;
    fn pick<N: Into<i64>>(&self, from: N) -> Option<i64>;
}

#[derive(Clone, Debug)]
struct Plain;

#[derive(Clone, Debug)]
struct Fixed(i64);

impl Zone for Plain {
    fn shift(&self, at: i64) -> i64 {
        at
    }
    fn pick<N: Into<i64>>(&self, from: N) -> Option<i64> {
        Some(from.into())
    }
}

impl Zone for Fixed {
    fn shift(&self, at: i64) -> i64 {
        at + self.0
    }
    fn pick<N: Into<i64>>(&self, from: N) -> Option<i64> {
        let at = from.into() - self.0;
        if at > 0 { Some(at) } else { None }
    }
}

trait Years: Sized {
    fn year(&self) -> i64;
    fn with_year(&self, year: i64) -> Option<Self>;
}

#[derive(Clone, Debug)]
struct Time<Z> {
    at: i64,
    zone: Z,
}

impl<Z: Zone> Years for Time<Z> {
    fn year(&self) -> i64 {
        self.zone.shift(self.at) / 100
    }
    fn with_year(&self, year: i64) -> Option<Self> {
        let rest = self.at % 100;
        let at = self.zone.pick(year * 100 + rest)?;
        Some(Time { at, zone: self.zone.clone() })
    }
}

impl<Z: Zone> Time<Z> {
    fn years_since(&self, base: Self) -> Option<i64> {
        let years = self.year() - base.year();
        if years >= 0 { Some(years) } else { None }
    }
    fn older(&self, base: Self) -> bool {
        self.years_since(base).is_none()
    }
}

fn trunc<T: Years>(at: i64, original: T) -> (i64, Option<T>) {
    (original.year(), original.with_year(at / 100 - 1))
}

trait Round: Sized {
    fn round(self) -> (i64, Option<Self>);
}

impl<Z: Zone> Round for Time<Z> {
    fn round(self) -> (i64, Option<Self>) {
        trunc(self.at, self)
    }
}

fn main() {
    let a = Time { at: 202_345, zone: Plain };
    let b = Time { at: 201_999, zone: Fixed(10) };
    println!("{:?} {:?}", a.years_since(Time { at: 200_000, zone: Plain }), b.years_since(Time { at: 209_900, zone: Fixed(0) }));
    println!("{} {}", a.older(a.clone()), b.older(Time { at: 209_900, zone: Fixed(0) }));
    println!("{:?} {:?}", a.with_year(1999), b.with_year(0));
    println!("{:?} {:?}", a.round(), b.round());
}
