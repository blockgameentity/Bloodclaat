// A crate that names its range types through aliases with number parameters, as `deranged` does.
#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RangedI8<const MIN: i8, const MAX: i8>(i8);

impl<const MIN: i8, const MAX: i8> RangedI8<MIN, MAX> {
    pub const fn new(value: i8) -> Option<Self> {
        if value < MIN || value > MAX { None } else { Some(Self(value)) }
    }
    pub const fn get(self) -> i8 {
        self.0
    }
    pub const fn neg(self) -> Self {
        Self(-self.0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OptionRangedI8<const MIN: i8, const MAX: i8>(Option<RangedI8<MIN, MAX>>);

impl<const MIN: i8, const MAX: i8> OptionRangedI8<MIN, MAX> {
    pub const fn none() -> Self {
        Self(None)
    }
    pub const fn some(value: RangedI8<MIN, MAX>) -> Self {
        Self(Some(value))
    }
    pub const fn get(self) -> Option<RangedI8<MIN, MAX>> {
        self.0
    }
}

pub type ri8<const MIN: i8, const MAX: i8> = RangedI8<MIN, MAX>;
pub type Option_ri8<const MIN: i8, const MAX: i8> = OptionRangedI8<MIN, MAX>;
pub type Pair<T, const MAX: i8> = (T, RangedI8<0, MAX>);
