// The default methods of a visitor of `Option<T>`, as `serde` writes them. One turns `self` into
// `dyn`, which only a copy for a type can, so those that call it on `self` are copied too.
use std::fmt;
use std::marker::PhantomData;
pub trait Named {
    fn said(&self) -> String;
}
pub trait Error: Sized {
    fn refused(exp: &dyn Named, v: i64) -> Self;
    fn text(self) -> String;
}
pub struct Plain {
    pub said: String,
}
impl Error for Plain {
    fn refused(exp: &dyn Named, v: i64) -> Self {
        Plain { said: format!("{} takes no {v}", exp.said()) }
    }
    fn text(self) -> String {
        self.said
    }
}
pub trait Visitor: Sized + Named {
    type Value: fmt::Debug;
    fn visit_i64<E: Error>(self, v: i64) -> Result<Self::Value, E> {
        Err(E::refused(&self, v))
    }
    fn visit_i32<E: Error>(self, v: i32) -> Result<Self::Value, E> {
        self.visit_i64(v as i64)
    }
    fn visit_i16<E: Error>(self, v: i16) -> Result<Self::Value, E> {
        self.visit_i32(v as i32)
    }
}
pub struct OptionVisitor<T> {
    marker: PhantomData<T>,
}
impl<T: fmt::Debug> Named for OptionVisitor<T> {
    fn said(&self) -> String {
        "option".to_string()
    }
}
impl<T: fmt::Debug> Visitor for OptionVisitor<T> {
    type Value = Option<T>;
}
fn show<V: fmt::Debug>(r: Result<V, Plain>) -> String {
    match r {
        Ok(v) => format!("{v:?}"),
        Err(e) => e.text(),
    }
}
pub fn run() -> String {
    let v: OptionVisitor<u8> = OptionVisitor { marker: PhantomData };
    let a = show(v.visit_i16(3));
    let w: OptionVisitor<String> = OptionVisitor { marker: PhantomData };
    let b = show(w.visit_i32(4));
    format!("{a}; {b}")
}
