//@ gap: a `&mut` kept by a type parameter in what a function answers
// A struct around a `&mut` that a function is given, as image's `GenericImage::sub_image` and `crop`.
struct Part<I> {
    image: I,
    x: u32,
}

impl<I> Part<I> {
    fn new(image: I, x: u32) -> Part<I> {
        Part { image, x }
    }
}

trait Image {
    fn put(&mut self, x: u32, v: u8);
    fn part(&mut self, x: u32) -> Part<&mut Self>
    where
        Self: Sized,
    {
        Part::new(self, x)
    }
}

struct Buffer {
    all: Vec<u8>,
}

impl Image for Buffer {
    fn put(&mut self, x: u32, v: u8) {
        self.all[x as usize] = v;
    }
}

fn crop<I: Image>(image: &mut I, x: u32) -> Part<&mut I> {
    Part::new(image, x)
}

fn main() {
    let mut b = Buffer { all: vec![0; 4] };
    let p = b.part(1);
    p.image.put(p.x, 5);
    let q = crop(&mut b, 2);
    q.image.put(q.x, 6);
    println!("{:?}", b.all);
}
