use std::fmt;

/// A name held in an array as long as itself.
pub struct FieldName<const N: usize>([u8; N]);

impl<const N: usize> FieldName<N> {
    pub const fn new(input: &str) -> Self {
        let bytes = input.as_bytes();
        let mut output = [0u8; N];
        let mut read = 0;
        while read < bytes.len() {
            output[read] = bytes[read];
            read += 1;
        }
        assert!(read == N);
        Self(output)
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(self.0.as_slice()).unwrap()
    }

    pub fn size(&self) -> usize {
        N
    }
}

impl FieldName<0> {
    pub const fn len(input: &str) -> usize {
        input.len()
    }
}

impl<const N: usize> fmt::Debug for FieldName<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}[{}]", self.as_str(), N)
    }
}

pub fn total<const K: usize>(values: [u32; K]) -> u32 {
    let mut sum = K as u32 * 100;
    for v in values {
        sum += v;
    }
    sum
}

pub fn filled<const K: usize>(of: u8) -> [u8; K] {
    [of; K]
}

pub struct Ring<T, const N: usize> {
    slots: [T; N],
    next: usize,
}

impl<T: Copy, const N: usize> Ring<T, N> {
    pub fn new(of: T) -> Self {
        Ring { slots: [of; N], next: 0 }
    }

    pub fn push(&mut self, v: T) {
        self.slots[self.next % N] = v;
        self.next += 1;
    }

    pub fn first(&self) -> T {
        self.slots[0]
    }
}

pub fn own() -> u32 {
    total([1, 2, 3]) + total([4; 5])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid<const W: usize, const H: usize> {
    pub cells: [[u8; W]; H],
}

impl<const W: usize, const H: usize> Grid<W, H> {
    pub fn new() -> Self {
        Grid { cells: [[0; W]; H] }
    }

    pub fn area(&self) -> usize {
        W * H
    }

    /// The method's own constant, after the type's.
    pub fn row<const Y: usize>(&self) -> [u8; W] {
        self.cells[Y]
    }

    pub fn twice(&self) -> usize {
        self.area() * 2
    }
}

const WIDTH: usize = 2 + 1;

/// Lengths named by a constant of the module.
pub struct Row {
    pub cells: [u8; WIDTH],
    pub name: FieldName<WIDTH>,
}

pub struct Flag<const ON: bool>;

impl<const ON: bool> Flag<ON> {
    pub fn word(&self) -> &'static str {
        if ON { "on" } else { "off" }
    }
}

/// A trait of the program, implemented for types with const generics.
pub trait Sized2 {
    fn count(&self) -> usize;

    fn twice_count(&self) -> usize {
        self.count() * 2
    }
}

impl<const N: usize> Sized2 for FieldName<N> {
    fn count(&self) -> usize {
        N
    }
}

impl<T: Copy, const N: usize> Sized2 for Ring<T, N> {
    fn count(&self) -> usize {
        N + self.next
    }
}

pub fn counted<S: Sized2>(of: &S) -> usize {
    of.twice_count()
}
