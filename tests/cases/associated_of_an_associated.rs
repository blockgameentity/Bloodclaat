// A method that answers an associated type of an associated type, as libm's `Int::signed`.
pub trait Int: Copy + std::fmt::Debug {
    type OtherSign: Int;
    type Unsigned: Int;
    const BITS: u32;

    fn signed(self) -> <Self::Unsigned as Int>::OtherSign;
    fn unsigned(self) -> Self::Unsigned;
    fn abs_diff(self, other: Self) -> Self::Unsigned;
}

macro_rules! int {
    ($s:ty, $u:ty) => {
        impl Int for $s {
            type OtherSign = $u;
            type Unsigned = $u;
            const BITS: u32 = <$s>::BITS;
            fn signed(self) -> $s {
                self
            }
            fn unsigned(self) -> $u {
                self as $u
            }
            fn abs_diff(self, other: Self) -> $u {
                self.abs_diff(other)
            }
        }
        impl Int for $u {
            type OtherSign = $s;
            type Unsigned = $u;
            const BITS: u32 = <$u>::BITS;
            fn signed(self) -> $s {
                self as $s
            }
            fn unsigned(self) -> $u {
                self
            }
            fn abs_diff(self, other: Self) -> $u {
                self.abs_diff(other)
            }
        }
    };
}

int!(i8, u8);
int!(i32, u32);
int!(i64, u64);

pub trait Float: Copy {
    type Int: Int<OtherSign = Self::SignedInt, Unsigned = Self::Int>;
    type SignedInt: Int<OtherSign = Self::Int, Unsigned = Self::Int>;
    fn to_bits(self) -> Self::Int;
    fn to_bits_signed(self) -> Self::SignedInt {
        self.to_bits().signed()
    }
}

impl Float for f32 {
    type Int = u32;
    type SignedInt = i32;
    fn to_bits(self) -> u32 {
        self.to_bits()
    }
}

impl Float for f64 {
    type Int = u64;
    type SignedInt = i64;
    fn to_bits(self) -> u64 {
        self.to_bits()
    }
}

pub fn run() -> String {
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {}\n",
        200u8.signed(),
        (-7i32).signed(),
        (-7i64).unsigned(),
        Int::abs_diff(-100i8, 100),
        (-1.5f32).to_bits_signed(),
        (-0.0f64).to_bits_signed(),
        <u64 as Int>::BITS
    )
}
