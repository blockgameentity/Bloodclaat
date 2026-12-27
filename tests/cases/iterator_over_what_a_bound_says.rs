// An iterator over anything that has pixels, whose item is what the bound says of it: image's `Pixels`.
trait Wide {
    fn wide(self) -> u32;
}

impl Wide for u8 {
    fn wide(self) -> u32 {
        self as u32
    }
}

impl Wide for u16 {
    fn wide(self) -> u32 {
        self as u32
    }
}

trait Pixel: Copy {
    type Part: Copy + Wide;
    fn part(&self) -> Self::Part;
}

#[derive(Clone, Copy, Debug)]
struct Luma<T>(T);

impl<T: Copy + Wide> Pixel for Luma<T> {
    type Part = T;
    fn part(&self) -> T {
        self.0
    }
}

trait View {
    type Pixel: Pixel;
    fn size(&self) -> u32;
    fn get(&self, x: u32) -> Self::Pixel;
    fn pixels(&self) -> Pixels<'_, Self>
    where
        Self: Sized,
    {
        Pixels { image: self, x: 0, width: self.size() }
    }
}

struct Pixels<'a, I: ?Sized> {
    image: &'a I,
    x: u32,
    width: u32,
}

impl<I: View> Iterator for Pixels<'_, I> {
    type Item = (u32, I::Pixel);
    fn next(&mut self) -> Option<(u32, I::Pixel)> {
        if self.x >= self.width {
            None
        } else {
            let p = (self.x, self.image.get(self.x));
            self.x += 1;
            Some(p)
        }
    }
}

struct Row<P> {
    data: Vec<P>,
}

impl<P: Pixel> View for Row<P> {
    type Pixel = P;
    fn size(&self) -> u32 {
        self.data.len() as u32
    }
    fn get(&self, x: u32) -> P {
        self.data[x as usize]
    }
}

struct Grey;

impl View for Grey {
    type Pixel = Luma<u16>;
    fn size(&self) -> u32 {
        2
    }
    fn get(&self, x: u32) -> Luma<u16> {
        Luma(x as u16 * 300)
    }
}

fn total<I: View>(image: &I) -> u32 {
    let mut sum = 0;
    for (x, pixel) in image.pixels() {
        let _kept = pixel;
        sum += x * 1000 + 7;
    }
    sum
}

fn brighten<I: View<Pixel = Luma<u8>>>(image: &I, by: u8) -> Vec<u8> {
    let mut out = Vec::new();
    for (_, pixel) in image.pixels() {
        out.push(pixel.0.saturating_add(by));
    }
    out
}

fn main() {
    let row = Row { data: vec![Luma(3u8), Luma(250)] };
    println!("{} {} {:?}", total(&row), total(&Grey), brighten(&row, 10));
    let mut pixels = Grey.pixels();
    println!("{:?} {:?} {:?}", pixels.next(), pixels.next(), pixels.next().is_none());
    println!("{}", row.pixels().map(|(x, p)| x + u32::from(p.0)).sum::<u32>());
}
