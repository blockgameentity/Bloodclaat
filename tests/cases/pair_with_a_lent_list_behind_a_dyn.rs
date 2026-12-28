//! A trait's method that answers a number beside bytes it lends, in an `Option`: written by the trait, by a type over another
//! `dyn`, and called through a `Box<dyn>`.
trait Exchange: Send {
    fn part(&self) -> Option<(u16, &[u8])> {
        None
    }

    fn key(&self) -> &[u8];

    fn group(&self) -> u16;
}

struct Point {
    bytes: Vec<u8>,
}

impl Exchange for Point {
    fn key(&self) -> &[u8] {
        &self.bytes
    }

    fn group(&self) -> u16 {
        29
    }
}

struct Hybrid {
    classical: Box<dyn Exchange>,
    whole: Vec<u8>,
}

impl Exchange for Hybrid {
    fn part(&self) -> Option<(u16, &[u8])> {
        Some((self.classical.group(), self.classical.key()))
    }

    fn key(&self) -> &[u8] {
        &self.whole
    }

    fn group(&self) -> u16 {
        4588
    }
}

fn shares(with: &dyn Exchange) -> Vec<(u16, Vec<u8>)> {
    let mut out = vec![(with.group(), with.key().to_vec())];
    if let Some((group, key)) = with.part() {
        out.push((group, key.to_vec()));
    }
    out
}

fn main() {
    let point = Point { bytes: vec![1, 2, 3] };
    println!("{:?} {}", shares(&point), point.part().is_none());
    let hybrid = Hybrid { classical: Box::new(point), whole: vec![9, 8, 1, 2, 3] };
    println!("{:?}", shares(&hybrid));
    match hybrid.part() {
        Some((group, key)) => println!("{group} {key:?}"),
        None => println!("none"),
    }
}
