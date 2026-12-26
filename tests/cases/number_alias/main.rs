use bounds::{Option_ri8, Pair, ri8};

const LEAST: i8 = -59;

type Hours = ri8<-25, 25>;

#[derive(Clone, Copy, Debug)]
struct Offset {
    hours: Hours,
    minutes: ri8<{ LEAST }, 59>,
}

struct Parsed {
    hour: Option_ri8<-25, 25>,
    named: Pair<&'static str, 9>,
}

impl Offset {
    fn new(hours: i8, minutes: i8) -> Option<Offset> {
        Some(Offset { hours: Hours::new(hours)?, minutes: ri8::new(minutes)? })
    }
    fn neg(self) -> Offset {
        Offset { hours: self.hours.neg(), minutes: self.minutes.neg() }
    }
}

fn main() {
    let at = Offset::new(-3, 30).unwrap();
    println!("{:?} {:?}", at, at.neg());
    println!("{:?} {:?}", Offset::new(26, 0).is_none(), Offset::new(0, 60).is_none());
    let mut p = Parsed { hour: Option_ri8::none(), named: ("nine", ri8::new(9).unwrap()) };
    println!("{:?} {} {}", p.hour.get(), p.named.0, p.named.1.get());
    p.hour = Option_ri8::some(at.hours);
    println!("{:?} {}", p.hour.get(), p.hour.get().map_or(0, |h| h.get()));
}
