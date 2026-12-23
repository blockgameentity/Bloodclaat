pub struct Bag {
    pub items: Vec<u32>,
}

impl Bag {
    /// Answers only the place, so a caller in another crate writes through it.
    pub fn slot(&mut self, i: usize) -> &mut u32 {
        &mut self.items[i + 1]
    }
}
