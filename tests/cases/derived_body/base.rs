/// Nobody names this type: what its derived impls say of it is read only once somebody does, so the
/// hand-written `Display` is left out, gap and all.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct Unused(u32);

impl std::fmt::Display for Unused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", std::any::type_name::<u8>())
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct Named(pub u32);

impl std::fmt::Display for Named {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "named {}", self.0)
    }
}

/// Written by hand, and needed by the derive of what holds one, which nobody names.
pub struct Inner(u32);

impl std::fmt::Debug for Inner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "inner {}", self.0)
    }
}

#[derive(Debug)]
pub struct Holder {
    pub inner: Inner,
}

pub fn largest() -> Named {
    let (a, b) = (Named(3), Named(2));
    if a > b { a } else { b }
}
