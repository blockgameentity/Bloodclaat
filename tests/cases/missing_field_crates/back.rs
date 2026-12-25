use source::{Fail, Source, Visit, Want};
use std::marker::PhantomData;

pub fn missing_field<'de, V: Want<'de>, E: Fail>(field: &'static str) -> Result<V, E> {
    struct Missing<E>(&'static str, PhantomData<E>);

    impl<'de, E> Source<'de> for Missing<E>
    where
        E: Fail, {
        type Error = E;

        fn get<V: Visit<'de>>(self, _: V) -> Result<u32, E> {
            Err(E::missing(self.0))
        }

        fn option<V: Visit<'de>>(self, visitor: V) -> Result<u32, E> {
            Ok(visitor.none())
        }
    }

    Want::want(Missing(field, PhantomData))
}

