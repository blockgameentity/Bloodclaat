//! Default methods with type parameters whose bounds name `Self`.
use std::marker::PhantomData;

pub trait Extends<B> {
    fn code(&self) -> u32;
}

pub trait Chain: Sized {
    fn id(&self) -> u32;
    fn push<T: Extends<Self>>(self, next: T) -> u32 {
        self.id() * 10 + next.code()
    }
}

pub struct Info(pub u32, pub PhantomData<u8>);
impl Chain for Info {
    fn id(&self) -> u32 {
        self.0
    }
}

pub struct Extra(pub u32);
impl Extends<Info> for Extra {
    fn code(&self) -> u32 {
        self.0
    }
}

pub fn run() -> String {
    format!("{}", Info(4, PhantomData).push(Extra(2)))
}
