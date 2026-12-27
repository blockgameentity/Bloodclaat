// A trait that lends an associated type to write to, as image's `GenericImage::get_pixel_mut`.
trait Channels: Copy {
    type Part: Copy;
    fn first(&self) -> Self::Part;
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rgb([u8; 3]);

impl Channels for Rgb {
    type Part = u8;
    fn first(&self) -> u8 {
        self.0[0]
    }
}

trait Image {
    type Pixel: Channels;
    fn pixel(&self, x: usize) -> Self::Pixel;
    fn pixel_mut(&mut self, x: usize) -> &mut Self::Pixel;
    fn put(&mut self, x: usize, p: Self::Pixel);
}

struct Buffer {
    all: Vec<Rgb>,
}

impl Image for Buffer {
    type Pixel = Rgb;
    fn pixel(&self, x: usize) -> Rgb {
        self.all[x]
    }
    fn pixel_mut(&mut self, x: usize) -> &mut Rgb {
        &mut self.all[x]
    }
    fn put(&mut self, x: usize, p: Rgb) {
        self.all[x] = p;
    }
}

fn copy_first<I: Image>(image: &mut I, to: usize) -> <I::Pixel as Channels>::Part {
    let p = image.pixel(0);
    image.put(to, p);
    let read = *image.pixel_mut(to);
    read.first()
}

fn main() {
    let mut b = Buffer { all: vec![Rgb([7, 2, 3]), Rgb([0, 0, 0])] };
    println!("{} {:?}", copy_first(&mut b, 1), b.all);
    println!("{:?}", b.pixel_mut(1));
}
