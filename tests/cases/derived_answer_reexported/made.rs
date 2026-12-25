//! A stand-in for clap, which only names clap_builder's items again.
pub use made_builder::*;

#[macro_export]
macro_rules! value_enum {
    ($t:ident: $($v:ident = $n:literal),*) => {
        impl $crate::ValueEnum for $t {
            fn value_variants() -> &'static [Self] {
                &[$($t::$v),*]
            }

            fn to_possible_value(&self) -> Option<$crate::builder::PossibleValue> {
                Some(match self {
                    $($t::$v => $crate::builder::PossibleValue { name: $n }),*
                })
            }
        }
    };
}
