//! A local of a `T: Copy` kept, changed and put in a list, beside the one it was copied from.
pub trait Mla: Copy {
    fn mla(a: Self, b: Self, c: Self) -> Self;
}
impl Mla for f64 {
    fn mla(a: f64, b: f64, c: f64) -> f64 {
        a * b + c
    }
}
impl Mla for i32 {
    fn mla(a: i32, b: i32, c: i32) -> i32 {
        a * b + c
    }
}
fn poly<T: Mla>(x: T, a0: T, a1: T, a2: T) -> T {
    let mut acc = a2;
    acc = Mla::mla(x, acc, a1);
    Mla::mla(x, acc, a0)
}
pub trait Interval: Clone + Copy + std::fmt::Debug + Default + Ord {
    type Bound: Copy + Ord;
    fn lower(&self) -> Self::Bound;
    fn upper(&self) -> Self::Bound;
    fn create(a: Self::Bound, b: Self::Bound) -> Self;
    fn union(&self, o: &Self) -> Option<Self> {
        if self.touches(o) {
            Some(Self::create(
                self.lower().min(o.lower()),
                self.upper().max(o.upper()),
            ))
        } else {
            None
        }
    }
    fn touches(&self, o: &Self) -> bool {
        self.lower() <= o.upper() && o.lower() <= self.upper()
    }
    fn less(&self, o: &Self) -> (Option<Self>, Option<Self>);
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct R {
    a: u8,
    b: u8,
}
impl Interval for R {
    type Bound = u8;
    fn lower(&self) -> u8 {
        self.a
    }
    fn upper(&self) -> u8 {
        self.b
    }
    fn create(a: u8, b: u8) -> R {
        R { a, b }
    }
    fn less(&self, o: &R) -> (Option<R>, Option<R>) {
        let l = if self.a < o.a {
            Some(R {
                a: self.a,
                b: self.b.min(o.a - 1),
            })
        } else {
            None
        };
        let r = if self.b > o.b {
            Some(R {
                a: self.a.max(o.b + 1),
                b: self.b,
            })
        } else {
            None
        };
        if l.is_none() { (r, None) } else { (l, r) }
    }
}
#[derive(Debug)]
struct Set<I> {
    ranges: Vec<I>,
}
impl<I: Interval> Set<I> {
    fn push(&mut self, mut interval: I) {
        let start = self
            .ranges
            .iter()
            .position(|r| r.touches(&interval))
            .unwrap_or(self.ranges.len());
        let mut end = start;
        for (i, after) in self.ranges[start..].iter().enumerate() {
            let Some(union) = interval.union(after) else {
                break;
            };
            interval = union;
            end = start + i + 1;
        }
        self.ranges.splice(start..end, std::iter::once(interval));
    }
    fn difference(&mut self, other: &Set<I>) {
        let drain_end = self.ranges.len();
        let (mut a, mut b) = (0, 0);
        'outer: while a < drain_end && b < other.ranges.len() {
            if other.ranges[b].upper() < self.ranges[a].lower() {
                b += 1;
                continue;
            }
            if self.ranges[a].upper() < other.ranges[b].lower() {
                let range = self.ranges[a];
                self.ranges.push(range);
                a += 1;
                continue;
            }
            let mut range = self.ranges[a];
            while b < other.ranges.len() && range.touches(&other.ranges[b]) {
                let old = range;
                range = match range.less(&other.ranges[b]) {
                    (None, None) => {
                        a += 1;
                        continue 'outer;
                    }
                    (Some(r), None) | (None, Some(r)) => r,
                    (Some(l), Some(r)) => {
                        self.ranges.push(l);
                        r
                    }
                };
                if other.ranges[b].upper() > old.upper() {
                    break;
                }
                b += 1;
            }
            self.ranges.push(range);
            a += 1;
        }
        while a < drain_end {
            let range = self.ranges[a];
            self.ranges.push(range);
            a += 1;
        }
        self.ranges.drain(..drain_end);
    }
}
pub fn run() -> String {
    let mut s = Set {
        ranges: vec![R { a: 1, b: 5 }, R { a: 8, b: 9 }],
    };
    s.push(R { a: 5, b: 8 });
    s.push(R { a: 20, b: 30 });
    let one = format!("{s:?}");
    s.difference(&Set {
        ranges: vec![R { a: 3, b: 4 }, R { a: 7, b: 22 }, R { a: 25, b: 25 }],
    });
    format!(
        "{} {} {one} {s:?}",
        poly(2.0, 1.0, 0.5, 3.0),
        poly(3, 1, 2, 4)
    )
}
