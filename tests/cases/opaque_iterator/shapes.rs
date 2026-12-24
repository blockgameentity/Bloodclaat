pub struct Run<'t, T> {
    all: &'t [T],
    at: usize,
}

impl<'t, T: Clone> Run<'t, T> {
    pub fn new(all: &'t [T], at: usize) -> Self {
        Run { all, at }
    }

    pub fn previous(&self) -> impl Iterator<Item = &'t T> {
        let at = self.at;
        self.all[0..at].iter().rev()
    }
}
