//! An `else if` that needs lines before it, and a closure in a method of a generic type.
struct Slots {
    low: Vec<Option<u32>>,
    high: Vec<Option<u32>>,
}
impl Slots {
    fn remove(&mut self, id: u32) {
        if id == 0 {
        } else if id >= 100 {
            if let Some(place) = self.high.get_mut((id - 100) as usize) {
                *place = None;
            }
        } else if let Some(place) = self.low.get_mut((id - 1) as usize) {
            *place = None;
        }
    }
}
struct Held<T> {
    items: Vec<T>,
}
impl<T: Clone> Held<T> {
    fn count_to(&self, n: usize) -> usize {
        let take = |held: &Held<T>| held.items.iter().take(n).count();
        take(self)
    }
}
pub fn run() -> String {
    let mut s = Slots { low: vec![Some(1), Some(2), Some(3)], high: vec![Some(4), Some(5)] };
    for id in [0, 2, 101, 9, 200] {
        s.remove(id);
    }
    let h = Held { items: vec![1u8, 2, 3] };
    format!("{:?} {:?} {}\n", s.low, s.high, h.count_to(2))
}
