//! A list lent from a field to a method of its own item.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Range {
    lo: u8,
    hi: u8,
}
pub trait Interval: Copy + std::fmt::Debug {
    fn fold(&self, into: &mut Vec<Self>) -> Result<(), u8>;
}
impl Interval for Range {
    fn fold(&self, into: &mut Vec<Self>) -> Result<(), u8> {
        if self.lo == 0 {
            return Err(9);
        }
        into.push(Range {
            lo: self.lo + 32,
            hi: self.hi + 32,
        });
        Ok(())
    }
}
#[derive(Debug)]
pub struct IntervalSet<I> {
    ranges: Vec<I>,
    folded: bool,
}
impl<I: Interval> IntervalSet<I> {
    fn canonicalize(&mut self) {
        self.ranges.reverse();
        self.ranges.reverse();
    }
    pub fn fold_simple(&mut self) -> Result<(), u8> {
        if self.folded {
            return Ok(());
        }
        let len = self.ranges.len();
        for i in 0..len {
            let range = self.ranges[i];
            if let Err(err) = range.fold(&mut self.ranges) {
                self.canonicalize();
                return Err(err);
            }
        }
        self.canonicalize();
        self.folded = true;
        Ok(())
    }
}
pub fn run() -> String {
    let mut s = IntervalSet {
        ranges: vec![Range { lo: 65, hi: 70 }, Range { lo: 71, hi: 72 }],
        folded: false,
    };
    let a = s.fold_simple();
    let mut t = IntervalSet {
        ranges: vec![Range { lo: 65, hi: 70 }, Range { lo: 0, hi: 2 }],
        folded: false,
    };
    let b = t.fold_simple();
    format!("{a:?} {s:?} {b:?} {t:?}")
}
