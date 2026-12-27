pub trait Steps {
    type Item;
    fn step(&mut self) -> Option<Self::Item>;
}

pub trait Done: Steps {
    fn done(&self) -> bool;
}
