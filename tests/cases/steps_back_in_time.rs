// `-` and `-=` of the program's own times over `std`'s, where what is taken off says which it is.
use std::ops::{Add, AddAssign, Sub, SubAssign};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Signed(i64);

#[derive(Clone, Copy, PartialEq)]
struct Moment(SystemTime);

impl Sub for Moment {
    type Output = Signed;
    fn sub(self, other: Self) -> Signed {
        match self.0.duration_since(other.0) {
            Ok(d) => Signed(d.as_secs() as i64),
            Err(e) => Signed(-(e.duration().as_secs() as i64)),
        }
    }
}
impl Sub<SystemTime> for Moment {
    type Output = Signed;
    fn sub(self, other: SystemTime) -> Signed {
        self - Moment(other)
    }
}
impl Sub<Signed> for Moment {
    type Output = Moment;
    fn sub(self, by: Signed) -> Moment {
        if by.0 < 0 { Moment(self.0 + Duration::from_secs(by.0.unsigned_abs())) } else { Moment(self.0 - Duration::from_secs(by.0 as u64)) }
    }
}
impl Sub<Duration> for Moment {
    type Output = Moment;
    fn sub(self, by: Duration) -> Moment {
        Moment(self.0 - by)
    }
}
impl SubAssign<Signed> for Moment {
    fn sub_assign(&mut self, by: Signed) {
        *self = *self - by;
    }
}
impl SubAssign<Duration> for Moment {
    fn sub_assign(&mut self, by: Duration) {
        *self = *self - by;
    }
}
impl Add<Signed> for SystemTime {
    type Output = SystemTime;
    fn add(self, by: Signed) -> SystemTime {
        (Moment(self) - Signed(-by.0)).0
    }
}
impl Sub<Signed> for SystemTime {
    type Output = SystemTime;
    fn sub(self, by: Signed) -> SystemTime {
        (Moment(self) - by).0
    }
}
impl AddAssign<Signed> for SystemTime {
    fn add_assign(&mut self, by: Signed) {
        *self = *self + by;
    }
}
impl SubAssign<Signed> for SystemTime {
    fn sub_assign(&mut self, by: Signed) {
        *self = *self - by;
    }
}

fn secs(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).unwrap().as_secs()
}

fn main() {
    let mut at = Moment(UNIX_EPOCH + Duration::from_secs(1000));
    at -= Duration::from_secs(10);
    println!("{}", secs(at.0));
    at -= Signed(-5);
    println!("{}", secs(at.0));
    println!("{:?} {:?}", at - Moment(UNIX_EPOCH), at - (UNIX_EPOCH + Duration::from_secs(2000)));
    let mut plain = at.0;
    plain += Signed(7);
    println!("{}", secs(plain));
    plain -= Signed(2);
    println!("{}", secs(plain));
}
