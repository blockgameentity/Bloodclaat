trait Fail: Clone {
    type Inner;
    fn inner(self) -> Self::Inner;
}

#[derive(Clone)]
struct Plain(u32);

impl Fail for Plain {
    type Inner = u32;
    fn inner(self) -> u32 {
        self.0 + 4
    }
}

trait Parse<E> {
    fn count(&self) -> u32;
    fn twice(&self) -> u32
    where
        E: Fail,
        E::Inner: Clone,
    {
        self.count() * 2
    }
}

struct Holds<E> {
    seen: Vec<E>,
}

impl<E: Clone> Parse<E> for Holds<E> {
    fn count(&self) -> u32 {
        self.seen.len() as u32
    }
}

pub fn run() -> String {
    let h = Holds { seen: vec![Plain(1), Plain(2)] };
    format!("{} {}", h.twice(), h.seen[0].clone().inner())
}
