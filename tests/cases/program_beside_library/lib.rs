//! A library that its program shares a name with.
use std::marker::PhantomData;

pub mod encoder {
    pub enum CaseHack {
        Enabled,
        Disabled,
    }

    impl CaseHack {
        pub fn label(&self) -> &'static str {
            match self {
                CaseHack::Enabled => "on",
                CaseHack::Disabled => "off",
            }
        }
    }
}

pub trait Marker<'de> {
    fn go();
}

pub trait Source {
    fn text(&self) -> String;
}

pub trait Build<'de> {
    fn build<S: Source>(source: S) -> Self;
    fn label(&self) -> &str;
}

/// A generic function of a bound whose method is generic, which is copied for each type.
pub struct Seed<T>(pub PhantomData<T>);

impl<T: for<'de> Build<'de>> Seed<T> {
    pub fn show<S: Source>(&self, source: S) {
        let made = T::build(source);
        println!("{}", made.label());
    }
}
