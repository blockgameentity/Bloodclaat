//@ gap: a write through what an iterator of the program lends
// An iterator of the program whose items are parts of a list lent to be written, as image's `pixels_mut`, and a loop
// that replaces each.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pixel([u8; 2]);

struct Buffer {
    pixels: Vec<Pixel>,
}

struct PixelsMut<'a> {
    left: &'a mut [Pixel],
}

impl<'a> Iterator for PixelsMut<'a> {
    type Item = &'a mut Pixel;

    fn next(&mut self) -> Option<&'a mut Pixel> {
        let left = std::mem::take(&mut self.left);
        let (first, rest) = left.split_first_mut()?;
        self.left = rest;
        Some(first)
    }
}

impl Buffer {
    fn pixels_mut(&mut self) -> PixelsMut<'_> {
        PixelsMut { left: &mut self.pixels }
    }
}

fn main() {
    let mut buffer = Buffer { pixels: vec![Pixel([0, 1]), Pixel([2, 3])] };
    for p in buffer.pixels_mut() {
        *p = Pixel([p.0[1], 9]);
    }
    println!("{:?}", buffer.pixels);
}
