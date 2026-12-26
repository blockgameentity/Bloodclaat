//! A struct that keeps a value of its parameter's associated type takes that type as a parameter of
//! its own in Blood. Its hand-written `PartialEq` compares two of any zones, and `Eq` says it for one:
//! a struct that derives both and keeps such a value, or a list or an `Option` of it, asks for them.
use std::fmt::Debug;

trait Zone: Sized {
    type Offset: Copy + Debug;
    fn offset(&self) -> Self::Offset;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Utc;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fixed(i64);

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

#[derive(Clone, Debug)]
struct Moment<Z: Zone> {
    at: i64,
    offset: Z::Offset,
}

impl<Z: Zone, Z2: Zone> PartialEq<Moment<Z2>> for Moment<Z> {
    fn eq(&self, other: &Moment<Z2>) -> bool {
        self.at == other.at
    }
}
impl<Z: Zone> Eq for Moment<Z> {}

fn moment<Z: Zone>(z: Z, at: i64) -> Moment<Z> {
    Moment { at, offset: z.offset() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Account {
    name: String,
    made: Moment<Utc>,
    closed: Option<Moment<Utc>>,
    seen: Vec<Moment<Utc>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Event {
    Made(Moment<Utc>),
    Moved { to: Moment<Fixed> },
    None,
}

fn main() {
    let a = Account { name: "a".into(), made: moment(Utc, 5), closed: None, seen: vec![moment(Utc, 6)] };
    let mut b = a.clone();
    println!("{} {}", a == b, a != b);
    b.closed = Some(moment(Utc, 9));
    println!("{} {}", a == b, a.seen == b.seen);
    b.closed = None;
    b.seen.push(moment(Utc, 7));
    println!("{} {}", a == b, a.made == b.made);
    println!("{}", moment(Utc, 5) == moment(Fixed(3), 5));
    println!("{}", moment(Fixed(2), 5) == moment(Fixed(3), 6));
    let events = [Event::Made(moment(Utc, 1)), Event::Moved { to: moment(Fixed(2), 1) }, Event::None];
    println!("{}", events.iter().filter(|e| **e == events[1]).count());
    println!("{}", events[0] == Event::Made(moment(Utc, 2)));
    println!("{a:?}");
}
