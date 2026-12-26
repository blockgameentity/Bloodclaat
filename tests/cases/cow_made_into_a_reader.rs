//! An `impl<E> Tr<E> for Cow<str>` whose associated type names `E`, called on a field, as toml's `KeyDeserializer`
//! asks serde's `IntoDeserializer` of its key.
use std::borrow::Cow;
use std::marker::PhantomData;

pub trait Failure: Sized {
    fn custom(text: &str) -> Self;
}

#[derive(Debug)]
pub struct KeyError(String);

impl Failure for KeyError {
    fn custom(text: &str) -> Self {
        KeyError(text.to_string())
    }
}

pub trait Visit<'de>: Sized {
    type Value;
    fn visit_str<E: Failure>(self, text: &str) -> Result<Self::Value, E>;
    fn visit_borrowed<E: Failure>(self, text: &'de str) -> Result<Self::Value, E> {
        self.visit_str(text)
    }
    fn visit_string<E: Failure>(self, text: String) -> Result<Self::Value, E> {
        self.visit_str(&text)
    }
}

pub trait Read<'de>: Sized {
    type Error: Failure;
    fn read_any<V: Visit<'de>>(self, visitor: V) -> Result<V::Value, Self::Error>;
}

pub trait IntoRead<'de, E: Failure> {
    type Reader: Read<'de, Error = E>;
    fn into_read(self) -> Self::Reader;
}

pub struct CowReader<'a, E> {
    value: Cow<'a, str>,
    marker: PhantomData<E>,
}

impl<'de, 'a, E: Failure> Read<'de> for CowReader<'a, E> {
    type Error = E;
    fn read_any<V: Visit<'de>>(self, visitor: V) -> Result<V::Value, E> {
        match self.value {
            Cow::Borrowed(text) => visitor.visit_str(text),
            Cow::Owned(text) => visitor.visit_string(text),
        }
    }
}

impl<'de, 'a, E: Failure> IntoRead<'de, E> for Cow<'a, str> {
    type Reader = CowReader<'a, E>;
    fn into_read(self) -> CowReader<'a, E> {
        CowReader { value: self, marker: PhantomData }
    }
}

pub struct StringReader<E> {
    value: String,
    marker: PhantomData<E>,
}

impl<'de, E: Failure> Read<'de> for StringReader<E> {
    type Error = E;
    fn read_any<V: Visit<'de>>(self, visitor: V) -> Result<V::Value, E> {
        visitor.visit_string(self.value)
    }
}

impl<'de, E: Failure> IntoRead<'de, E> for String {
    type Reader = StringReader<E>;
    fn into_read(self) -> StringReader<E> {
        StringReader { value: self, marker: PhantomData }
    }
}

pub struct NumberReader<E> {
    value: u32,
    marker: PhantomData<E>,
}

impl<'de, E: Failure> Read<'de> for NumberReader<E> {
    type Error = E;
    fn read_any<V: Visit<'de>>(self, visitor: V) -> Result<V::Value, E> {
        visitor.visit_string(format!("{}", self.value))
    }
}

impl<'de, E: Failure> IntoRead<'de, E> for u32 {
    type Reader = NumberReader<E>;
    fn into_read(self) -> NumberReader<E> {
        NumberReader { value: self, marker: PhantomData }
    }
}

pub struct KeyReader<'de> {
    key: Cow<'de, str>,
}

impl<'de> IntoRead<'de, KeyError> for KeyReader<'de> {
    type Reader = Self;
    fn into_read(self) -> Self {
        self
    }
}

impl<'de> Read<'de> for KeyReader<'de> {
    type Error = KeyError;
    fn read_any<V: Visit<'de>>(self, visitor: V) -> Result<V::Value, KeyError> {
        if self.key.len() == 1 {
            return 7u32.into_read().read_any(visitor);
        }
        self.key.into_read().read_any(visitor)
    }
}

pub struct Length;

impl<'de> Visit<'de> for Length {
    type Value = usize;
    fn visit_str<E: Failure>(self, text: &str) -> Result<usize, E> {
        if text.is_empty() { Err(E::custom("no key")) } else { Ok(text.len()) }
    }
}

pub struct Name;

impl<'de> Visit<'de> for Name {
    type Value = String;
    fn visit_str<E: Failure>(self, text: &str) -> Result<String, E> {
        Ok(text.to_uppercase())
    }
}

fn main() {
    println!("{:?}", KeyReader { key: Cow::Borrowed("title") }.read_any(Length));
    println!("{:?}", KeyReader { key: Cow::Owned("made".to_string()) }.read_any(Name));
    println!("{:?}", KeyReader { key: Cow::Borrowed("") }.read_any(Length));
    println!("{:?}", KeyReader { key: Cow::Borrowed("x") }.read_any(Name));
    let read: Result<usize, KeyError> = "owned".to_string().into_read().read_any(Length);
    println!("{read:?}");
}
