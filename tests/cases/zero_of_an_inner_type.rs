pub trait Zero {
    fn zero() -> Self;
}

pub trait Num: Zero {
    type Err;
    fn read(s: &str) -> Result<Self, Self::Err>
    where
        Self: Sized;
}

pub trait Primitive: Copy + Num {
    const TOP: u32;
}

impl Zero for u8 {
    fn zero() -> u8 {
        0
    }
}

impl Num for u8 {
    type Err = std::num::ParseIntError;
    fn read(s: &str) -> Result<u8, Self::Err> {
        s.parse()
    }
}

impl Primitive for u8 {
    const TOP: u32 = 255;
}

impl Zero for u16 {
    fn zero() -> u16 {
        0
    }
}

impl Num for u16 {
    type Err = std::num::ParseIntError;
    fn read(s: &str) -> Result<u16, Self::Err> {
        s.parse()
    }
}

impl Primitive for u16 {
    const TOP: u32 = 65535;
}

pub trait Pixel: Copy {
    type Part: Primitive;
    const COUNT: usize;
}

#[derive(Clone, Copy)]
pub struct Luma(pub u16);

#[derive(Clone, Copy)]
pub struct Rgb(pub [u8; 3]);

impl Pixel for Luma {
    type Part = u16;
    const COUNT: usize = 1;
}

impl Pixel for Rgb {
    type Part = u8;
    const COUNT: usize = 3;
}

pub struct Image<P: Pixel> {
    data: Vec<P::Part>,
    wide: usize,
    first: Option<P>,
}

impl<P: Pixel> Image<P> {
    pub fn new(wide: usize) -> Image<P> {
        Image { data: vec![P::Part::zero(); wide * P::COUNT], wide, first: None }
    }
    pub fn put(&mut self, at: usize, part: P::Part) {
        self.data[at] = part;
    }
    pub fn holds(&self) -> (usize, usize, bool) {
        (self.wide, self.data.len(), self.first.is_none())
    }
}

pub fn run() -> String {
    let mut a: Image<Rgb> = Image::new(2);
    let mut b: Image<Luma> = Image::new(4);
    a.put(5, 7);
    b.put(1, 700);
    format!("{:?} {:?} {:?} {:?} {:?} {}", a.holds(), a.data, b.holds(), b.data, u8::read("12").is_ok(), <u16 as Primitive>::TOP)
}
