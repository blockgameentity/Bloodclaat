//! A trait and a macro that writes methods of it, as `forward_to_deserialize_any!` does.
pub trait Visit {
    type Value;
    fn visit(self, found: u32) -> Self::Value;
}

pub trait Source {
    type Error;
    fn any<V: Visit>(self, visitor: V) -> Result<V::Value, Self::Error>;
    fn unit<V: Visit>(self, visitor: V) -> Result<V::Value, Self::Error>;
    fn name<V: Visit>(self, name: &'static str, visitor: V) -> Result<V::Value, Self::Error>;
}

#[macro_export]
macro_rules! forward_one {
    ($func:ident($($arg:ident : $ty:ty),*)) => {
        fn $func<V: $crate::Visit>(self, $($arg: $ty,)* visitor: V) -> ::std::result::Result<V::Value, <Self as $crate::Source>::Error> {
            $(
                let _ = $arg;
            )*
            self.any(visitor)
        }
    };
}

#[macro_export]
macro_rules! forward {
    ($($which:ident)*) => { $($crate::forward_each!{$which})* };
}

#[macro_export]
macro_rules! forward_each {
    (unit) => { $crate::forward_one!{unit()} };
    (name) => { $crate::forward_one!{name(name: &'static str)} };
}
