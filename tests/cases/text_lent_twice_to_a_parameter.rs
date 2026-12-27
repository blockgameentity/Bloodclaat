// `&" "` given for a `T` by value, whose trait has a blanket for `&T`: powerfmt's `Metadata::padded_width_of`.
use std::fmt::Display;

trait Shown: Display {
    fn wide(&self) -> usize;
}

impl Shown for u32 {
    fn wide(&self) -> usize {
        self.to_string().len()
    }
}

impl Shown for str {
    fn wide(&self) -> usize {
        self.len()
    }
}

impl<T: Shown + ?Sized> Shown for &T {
    fn wide(&self) -> usize {
        Shown::wide(*self)
    }
}

struct Width<T: Shown> {
    width: usize,
    of: Option<T>,
}

impl<T: Shown> Width<T> {
    fn width_of(value: T, extra: usize) -> usize
    where
        T: Copy,
    {
        value.wide() + extra
    }
    fn total(&self) -> usize {
        self.width + self.of.as_ref().map_or(0, |x| x.wide())
    }
}

struct Moment {
    date: u32,
    time: u32,
}

impl Moment {
    fn width(&self) -> usize {
        0 + Width::width_of(&self.date, 0) + Width::width_of(&" ", 1) + Width::width_of(&self.time, 2)
    }
}

fn main() {
    println!("{}", Moment { date: 20241231, time: 235959 }.width());
    println!("{}", Width { width: 3, of: Some(12u32) }.total());
    println!("{}", Width::width_of("name", 9));
}
