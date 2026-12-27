// A trait whose method answers a struct over a list of what its associated type's own trait names, as image's
// `GenericImageView::to_pixel_view`.
trait Pixel: Copy {
    type Subpixel: Copy;
}

#[derive(Clone, Copy)]
struct Rgb([u8; 3]);

impl Pixel for Rgb {
    type Subpixel = u8;
}

struct View<Buffer, P: Pixel>
where
    Buffer: AsRef<[P::Subpixel]>,
{
    inner: Buffer,
    first: Option<P>,
}

trait Image {
    type Pixel: Pixel;
    fn width(&self) -> usize;
    fn to_view(&self) -> Option<View<&[<Self::Pixel as Pixel>::Subpixel], Self::Pixel>> {
        None
    }
}

struct Buffer {
    all: Vec<u8>,
}

impl Image for Buffer {
    type Pixel = Rgb;
    fn width(&self) -> usize {
        self.all.len() / 3
    }
    fn to_view(&self) -> Option<View<&[u8], Rgb>> {
        Some(View { inner: &self.all[..], first: Some(Rgb([1, 2, 3])) })
    }
}

// The view is an image itself, and so holds a type made of itself.
impl<B: AsRef<[P::Subpixel]>, P: Pixel> Image for View<B, P> {
    type Pixel = P;
    fn width(&self) -> usize {
        self.inner.as_ref().len()
    }
    fn to_view(&self) -> Option<View<&[P::Subpixel], P>> {
        Some(View { inner: self.inner.as_ref(), first: self.first })
    }
}

struct Empty;

impl Image for Empty {
    type Pixel = Rgb;
    fn width(&self) -> usize {
        0
    }
}

fn main() {
    let b = Buffer { all: vec![1, 2, 3, 4, 5, 6] };
    let v = b.to_view().unwrap();
    println!("{} {} {}", b.width(), v.inner.len(), v.first.map_or(0, |p| p.0[1]));
    let again = v.to_view().unwrap();
    println!("{} {}", v.width(), again.width());
    println!("{}", Empty.to_view().is_none());
}
