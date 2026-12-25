pub trait Fail {
    fn missing(name: &'static str) -> Self;
}

pub trait Visit {
    fn number(self, n: u32) -> u32;
}

pub trait Source {
    type Error: Fail;
    fn any<V: Visit>(self, visitor: V) -> Result<u32, Self::Error>;
    fn seq<V: Visit>(self, visitor: V) -> Result<u32, Self::Error>;
    fn text<V: Visit>(self, visitor: V) -> Result<u32, Self::Error>;
}

#[macro_export]
macro_rules! forward_to_any {
    ($($name:ident)*) => {$(
        fn $name<V: $crate::Visit>(self, visitor: V) -> Result<u32, Self::Error> {
            self.any(visitor)
        }
    )*};
}

pub trait Want: Sized {
    fn want<S: Source>(source: S) -> Result<Self, S::Error>;
}

pub struct Keep;

impl Visit for Keep {
    fn number(self, n: u32) -> u32 {
        n
    }
}

impl Want for u32 {
    fn want<S: Source>(source: S) -> Result<u32, S::Error> {
        source.seq(Keep)
    }
}
