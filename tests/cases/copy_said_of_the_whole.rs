pub trait Pixel: Copy + Clone {
    type Sub;
    fn first(&self) -> Self::Sub;
}

pub trait Coloured: Pixel {
    const NAME: &'static str;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb<T>(pub [T; 3]);

impl Pixel for Rgb<u8> {
    type Sub = u8;
    fn first(&self) -> u8 {
        self.0[0]
    }
}

impl Pixel for Rgb<u16> {
    type Sub = u16;
    fn first(&self) -> u16 {
        self.0[0]
    }
}

impl Coloured for Rgb<u8> {
    const NAME: &'static str = "rgb8";
}

impl Coloured for Rgb<u16> {
    const NAME: &'static str = "rgb16";
}

pub struct Image<P> {
    all: Vec<P>,
}

impl<S> Image<Rgb<S>>
where
    Rgb<S>: Coloured,
{
    pub fn turned(mut self) -> Vec<Rgb<S>> {
        for p in self.all.iter_mut() {
            p.0.reverse();
        }
        self.all
    }
}

pub fn run() -> String {
    let a = Image { all: vec![Rgb([1u8, 2, 3]), Rgb([4, 5, 6])] }.turned();
    let b = Image { all: vec![Rgb([100u16, 200, 300])] }.turned();
    format!("{:?} {:?} {} {} {}", a, b, a[0].first(), b[0].first(), <Rgb<u16> as Coloured>::NAME)
}
