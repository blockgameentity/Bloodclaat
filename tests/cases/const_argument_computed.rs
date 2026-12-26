// A const argument that is computed: rustdoc writes it as `{ _ }`, and the bodies have the number.
#[derive(Clone, Copy)]
struct Ranged<const MIN: u8, const MAX: u8>(u8);

impl<const MIN: u8, const MAX: u8> Ranged<MIN, MAX> {
    fn get(self) -> u8 {
        self.0
    }
}

const fn per_day() -> u8 {
    24
}

type Hours = Ranged<0, { per_day() - 1 }>;

struct Clock {
    hour: Hours,
}

fn make(hour: Hours) -> Clock {
    Clock { hour }
}

fn hour_of(c: &Clock) -> Hours {
    c.hour
}

fn main() {
    let c = make(Ranged(7));
    println!("{}", hour_of(&c).get());
}
