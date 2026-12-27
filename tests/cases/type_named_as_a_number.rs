// A struct of the program's own under the name of a number type, in a list of an enum that is printed: half's `f16`
// in tiff's `DecodingResult`.
mod half {
    use std::fmt;

    #[allow(non_camel_case_types)]
    #[derive(Clone, Copy, Default, PartialEq)]
    #[repr(transparent)]
    pub struct f16(u16);

    impl f16 {
        pub const ONE: f16 = f16(0x3C00);
        pub const fn from_bits(bits: u16) -> f16 {
            f16(bits)
        }
        pub fn to_f32(self) -> f32 {
            let e = ((self.0 >> 10) & 31) as i32 - 15;
            let m = (self.0 & 1023) as f32 / 1024.0 + 1.0;
            m * (e as f32).exp2()
        }
    }

    impl fmt::Debug for f16 {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            fmt::Debug::fmt(&self.to_f32(), f)
        }
    }
}

use half::f16;

#[derive(Debug, Clone, PartialEq)]
enum Decoded {
    U8(Vec<u8>),
    F16(Vec<f16>),
}

fn main() {
    println!("{:?}", Decoded::F16(vec![f16::ONE, f16::from_bits(0x4100)]));
    let named = Some(Decoded::F16(vec![f16::ONE]));
    println!("{named:?} {:?} {:?}", (1, f16::ONE), [f16::ONE; 2]);
    println!("{:?} {:?}", Decoded::U8(vec![1]), Decoded::F16(vec![f16::default(); 0]));
}
