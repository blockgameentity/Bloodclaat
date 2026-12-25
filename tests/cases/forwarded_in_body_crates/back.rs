use source::{Fail, Source, Visit, Want};
use std::marker::PhantomData;

pub fn missing_field<V: Want, E: Fail>(field: &'static str) -> Result<V, E> {
    struct Missing<E>(&'static str, PhantomData<E>);

    impl<E: Fail> Source for Missing<E> {
        type Error = E;

        fn any<V: Visit>(self, _visitor: V) -> Result<u32, E> {
            Err(E::missing(self.0))
        }

        source::forward_to_any! {
            seq text
        }
    }

    Want::want(Missing(field, PhantomData))
}
