// A conversion from every type to itself by a blanket, beside ones between two types: image's samples.
trait Primitive: Copy + PartialOrd {
    const MAX: Self;
}

impl Primitive for u8 {
    const MAX: Self = u8::MAX;
}
impl Primitive for u16 {
    const MAX: Self = u16::MAX;
}
impl Primitive for f32 {
    const MAX: Self = 1.0;
}

trait FromPrimitive<Component> {
    fn from_primitive(component: Component) -> Self;
}

impl<T: Primitive> FromPrimitive<T> for T {
    fn from_primitive(sample: T) -> Self {
        sample
    }
}

fn normalize_float(float: f32, max: f32) -> f32 {
    let clamped = if !(float < 1.0) { 1.0 } else { float.max(0.0) };
    (clamped * max).round()
}

impl FromPrimitive<f32> for u8 {
    fn from_primitive(float: f32) -> Self {
        normalize_float(float, u8::MAX as f32) as u8
    }
}

impl FromPrimitive<u16> for u8 {
    fn from_primitive(c16: u16) -> Self {
        ((c16 as u32 + 128) / 257) as u8
    }
}

impl FromPrimitive<u8> for u16 {
    fn from_primitive(c8: u8) -> Self {
        let x = c8 as u16;
        (x << 8) | x
    }
}

impl FromPrimitive<u8> for f32 {
    fn from_primitive(int: u8) -> Self {
        (int as f32 / u8::MAX as f32).clamp(0.0, 1.0)
    }
}

fn row(input: &[u8]) -> Vec<u16> {
    input.iter().map(|&l| u16::from_primitive(l)).collect()
}

fn kept(input: &[u8]) -> Vec<[u8; 2]> {
    input.iter().map(|l| [u8::from_primitive(*l), <u8 as Primitive>::MAX]).collect()
}

fn main() {
    println!("{:?} {:?}", row(&[0, 1, 200]), kept(&[3, 4]));
    let wide: u8 = FromPrimitive::from_primitive(65_000u16);
    println!("{wide} {} {}", u8::from_primitive(0.5f32), u8::from_primitive(f32::NAN));
    println!("{:.4} {}", f32::from_primitive(51u8), f32::from_primitive(0.25f32));
    println!("{}", <u16 as FromPrimitive<u16>>::from_primitive(9) == 9 && u16::MAX == <u16 as Primitive>::MAX);
}
