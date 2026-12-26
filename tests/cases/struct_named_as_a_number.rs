//! A struct whose name is a number type in Blood, as half's `f16`: its constants, methods, impls and
//! derived `Debug`, from its own module and from another.
mod binary16 {
    #[allow(non_camel_case_types)]
    #[derive(Clone, Copy, Default, PartialEq, Debug)]
    pub struct f16(u16);

    impl f16 {
        pub const ONE: f16 = f16(0x3C00);
        pub const fn from_bits(bits: u16) -> f16 { f16(bits) }
        pub fn to_bits(self) -> u16 { self.0 }
        pub fn is_nan(self) -> bool { self.0 & 0x7FFF > 0x7C00 }
    }

    impl std::ops::Neg for f16 {
        type Output = f16;
        fn neg(self) -> f16 { f16(self.0 ^ 0x8000) }
    }
}

use binary16::f16;

struct Sample { value: f16, all: Vec<f16> }

pub fn run() -> String {
    let s = Sample { value: -f16::ONE, all: vec![f16::default(), f16::from_bits(0x7E00)] };
    let nans = s.all.iter().filter(|v| v.is_nan()).count();
    format!("{:x} {:?} {} {}", s.value.to_bits(), s.all, nans, s.value == f16::ONE)
}
