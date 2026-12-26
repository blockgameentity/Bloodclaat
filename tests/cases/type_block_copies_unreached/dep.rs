use std::any::Any;

mod util {
    pub(crate) fn align(offset: usize, size: usize) -> usize {
        (offset + (size - 1)) & !(size - 1)
    }
}

pub trait Describe {
    fn describe(&self) -> String;
    /// Nothing calls it: it is left out, the override with it and what that calls.
    fn link(&self) -> Option<usize> {
        None
    }
}

pub struct Wrap<T> {
    pub value: T,
}

impl<T: Any + std::fmt::Debug> Describe for Wrap<T> {
    fn describe(&self) -> String {
        match (&self.value as &dyn Any).downcast_ref::<u32>() {
            Some(n) => format!("number {n}"),
            None => format!("other {:?}", self.value),
        }
    }
    fn link(&self) -> Option<usize> {
        let size = (&self.value as &dyn Any).downcast_ref::<u32>()?;
        Some(util::align(*size as usize, 4))
    }
}
