// Two conversions of one source whose types differ by a marker alone, asn1-rs' TaggedValue<T, E, Explicit, ..> and
// <T, E, Implicit, ..>, each by value and by reference: a call takes the one that makes its answer.
use std::marker::PhantomData;

pub struct Explicit;
pub struct Implicit;

#[derive(Clone, Debug)]
pub struct Any {
    pub tag: u32,
    pub data: Vec<u8>,
}

pub trait Named {
    const TAG: u32;
    fn of(any: &Any) -> Result<Self, String> where Self: Sized;
}

impl Named for u16 {
    const TAG: u32 = 40;
    fn of(any: &Any) -> Result<u16, String> {
        any.data.first().map(|x| *x as u16).ok_or("empty".to_string())
    }
}

pub struct Tagged<T, Kind> {
    pub inner: T,
    kind: PhantomData<Kind>,
}

impl<T: Named> TryFrom<Any> for Tagged<T, Explicit> {
    type Error = String;
    fn try_from(any: Any) -> Result<Self, String> {
        Self::try_from(&any)
    }
}

impl<T: Named> TryFrom<&Any> for Tagged<T, Explicit> {
    type Error = String;
    fn try_from(any: &Any) -> Result<Self, String> {
        if any.tag != 2 {
            return Err(format!("explicit {} for {}", any.tag, 2));
        }
        Ok(Tagged { inner: T::of(&Any { tag: T::TAG, data: any.data[1..].to_vec() })?, kind: PhantomData })
    }
}

impl<T: Named> TryFrom<Any> for Tagged<T, Implicit> {
    type Error = String;
    fn try_from(any: Any) -> Result<Self, String> {
        TryFrom::try_from(&any)
    }
}

impl<T: Named> TryFrom<&Any> for Tagged<T, Implicit> {
    type Error = String;
    fn try_from(any: &Any) -> Result<Self, String> {
        if any.tag != 2 {
            return Err(format!("implicit {} for {}", any.tag, 2));
        }
        let any = Any { tag: T::TAG, data: any.data.clone() };
        Ok(Tagged { inner: T::of(&any)?, kind: PhantomData })
    }
}

pub fn run() -> String {
    let any = |tag| Any { tag, data: vec![7, 9] };
    let explicit = |tag| Tagged::<u16, Explicit>::try_from(any(tag)).map(|x| x.inner);
    let implicit = |tag| Tagged::<u16, Implicit>::try_from(any(tag)).map(|x| x.inner);
    let other = Tagged::<u16, Implicit>::try_from(&any(2)).map(|x| x.inner);
    format!("{:?} {:?} {:?} {:?} {:?}", explicit(2), explicit(5), implicit(2), implicit(5), other)
}
