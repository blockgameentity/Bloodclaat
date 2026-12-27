pub trait View {
    fn wide(&self) -> usize;
    fn at(&self, x: usize) -> u8;
    fn part(&self, from: usize, len: usize) -> Part<&Self>
    where
        Self: Sized,
    {
        assert!(from + len <= self.wide());
        Part::new(self, from, len)
    }
}

#[derive(Clone, Copy)]
pub struct Part<I> {
    of: I,
    from: usize,
    len: usize,
}

impl<I> Part<I> {
    pub fn new(of: I, from: usize, len: usize) -> Part<I> {
        Part { of, from, len }
    }
    pub fn bounds(&self) -> (usize, usize) {
        (self.from, self.len)
    }
}

pub struct Row {
    data: Vec<u8>,
}

impl View for Row {
    fn wide(&self) -> usize {
        self.data.len()
    }
    fn at(&self, x: usize) -> u8 {
        self.data[x]
    }
}

pub fn run() -> String {
    let row = Row { data: vec![1, 2, 3, 4, 5] };
    let a = row.part(1, 3);
    let b = row.part(2, 3);
    format!("{:?} {:?} {} {} {}", a.bounds(), b.bounds(), a.of.at(a.from), b.of.at(b.from + b.len - 1), row.at(0))
}
