//! A stand-in for clap_builder: what a derive answers is declared in a module of its own.
pub mod builder {
    mod possible_value {
        #[derive(Clone)]
        pub struct PossibleValue {
            pub name: &'static str,
        }
    }

    pub use possible_value::PossibleValue;
}

pub trait ValueEnum: Sized + Clone {
    fn value_variants() -> &'static [Self];
    fn to_possible_value(&self) -> Option<builder::PossibleValue>;
}
