//! The traits of a self-describing format, as `serde_core` declares them.
use std::marker::PhantomData;

pub trait Error {
    fn custom(at: u32) -> Self;
}

pub trait DeserializeSeed<'de>: Sized {
    type Value;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error>;
}

pub trait Deserialize<'de>: Sized {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error>;
}

impl<'de, T: Deserialize<'de>> DeserializeSeed<'de> for PhantomData<T> {
    type Value = T;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<T, D::Error> {
        T::deserialize(d)
    }
}

pub trait Deserializer<'de>: Sized {
    type Error: Error;
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error>;
}

pub trait Visitor<'de>: Sized {
    type Value;
    fn visit_num<E: Error>(self, n: u32) -> Result<Self::Value, E>;
    fn visit_map<A: MapAccess<'de>>(self, access: A) -> Result<Self::Value, A::Error>;
}

pub trait MapAccess<'de> {
    type Error: Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Self::Error>;

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, Self::Error>;

    fn next_value<V: Deserialize<'de>>(&mut self) -> Result<V, Self::Error> {
        self.next_value_seed(PhantomData)
    }

    fn next_entry<K: Deserialize<'de>, V: Deserialize<'de>>(&mut self) -> Result<Option<(K, V)>, Self::Error> {
        match self.next_key_seed(PhantomData::<K>)? {
            Some(key) => Ok(Some((key, self.next_value_seed(PhantomData::<V>)?))),
            None => Ok(None),
        }
    }
}
