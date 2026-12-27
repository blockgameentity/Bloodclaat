// One name of an enum many times over in the constant list of an impl: tiff's `SAMPLE_FORMAT`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Format {
    Uint,
    Float,
}

trait Color {
    const BITS: &'static [u16];
    const FORMAT: &'static [Format];
    fn samples() -> usize {
        Self::FORMAT.len()
    }
}

struct Rgb;
struct Gray;

impl Color for Rgb {
    const BITS: &'static [u16] = &[8, 8, 8];
    const FORMAT: &'static [Format] = &[Format::Uint; 3];
}

impl Color for Gray {
    const BITS: &'static [u16] = &[32; 1];
    const FORMAT: &'static [Format] = &[Format::Float; 1];
}

fn show<C: Color>() {
    println!("{} {:?} {:?}", C::samples(), C::BITS, C::FORMAT);
}

fn main() {
    show::<Rgb>();
    show::<Gray>();
    println!("{}", Rgb::FORMAT[2] == Format::Uint);
}
