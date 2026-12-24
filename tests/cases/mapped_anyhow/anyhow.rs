//! A stand-in for `anyhow`, none of which is translated: the types, traits and macros the cases
//! use, under the crate's own paths, printing as it does.

use std::any::{Any, TypeId};
use std::error::Error as StdError;
use std::fmt::{self, Debug, Display, Write};
use std::ops::Deref;

trait Held: StdError + Send + Sync + 'static {
    fn find(&self, id: TypeId) -> Option<&dyn Any>;
}

struct Root<E>(E);
struct Message<M>(M);
struct Node<C> {
    context: C,
    next: Error,
}

macro_rules! shown_as {
    ($name:ident, $field:tt, $($bound:tt)+) => {
        impl<T: $($bound)+> Display for $name<T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                Display::fmt(&self.$field, f)
            }
        }
        impl<T: $($bound)+> Debug for $name<T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                Debug::fmt(&self.$field, f)
            }
        }
    };
}
shown_as!(Root, 0, StdError);
shown_as!(Message, 0, Display + Debug);
shown_as!(Node, context, Display + Debug);

impl<E: StdError> StdError for Root<E> {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.0.source()
    }
}
impl<M: Display + Debug> StdError for Message<M> {}
impl<C: Display + Debug> StdError for Node<C> {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&*self.next.head)
    }
}

impl<E: StdError + Send + Sync + 'static> Held for Root<E> {
    fn find(&self, id: TypeId) -> Option<&dyn Any> {
        (id == TypeId::of::<E>()).then_some(&self.0 as &dyn Any)
    }
}
impl<M: Display + Debug + Send + Sync + 'static> Held for Message<M> {
    fn find(&self, id: TypeId) -> Option<&dyn Any> {
        (id == TypeId::of::<M>()).then_some(&self.0 as &dyn Any)
    }
}
impl<C: Display + Debug + Send + Sync + 'static> Held for Node<C> {
    fn find(&self, id: TypeId) -> Option<&dyn Any> {
        if id == TypeId::of::<C>() { Some(&self.context as &dyn Any) } else { self.next.head.find(id) }
    }
}

pub struct Error {
    head: Box<dyn Held>,
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

pub struct Chain<'a> {
    next: Option<&'a (dyn StdError + 'static)>,
}

impl<'a> Iterator for Chain<'a> {
    type Item = &'a (dyn StdError + 'static);

    fn next(&mut self) -> Option<Self::Item> {
        let one = self.next?;
        self.next = one.source();
        Some(one)
    }
}

mod error {
    use super::*;

    impl Error {
        pub fn new<E: StdError + Send + Sync + 'static>(error: E) -> Self {
            Error { head: Box::new(Root(error)) }
        }

        pub fn msg<M: Display + Debug + Send + Sync + 'static>(message: M) -> Self {
            Error { head: Box::new(Message(message)) }
        }

        pub fn context<C: Display + Send + Sync + 'static + Debug>(self, context: C) -> Self {
            Error { head: Box::new(Node { context, next: self }) }
        }

        pub fn chain(&self) -> Chain<'_> {
            Chain { next: Some(&*self.head) }
        }

        pub fn root_cause(&self) -> &(dyn StdError + 'static) {
            self.chain().last().unwrap()
        }

        pub fn downcast_ref<E: Display + Debug + Send + Sync + 'static>(&self) -> Option<&E> {
            self.head.find(TypeId::of::<E>()).and_then(|found| found.downcast_ref())
        }

        pub fn is<E: Display + Debug + Send + Sync + 'static>(&self) -> bool {
            self.downcast_ref::<E>().is_some()
        }
    }
}

impl<E: StdError + Send + Sync + 'static> From<E> for Error {
    fn from(error: E) -> Self {
        Error::new(error)
    }
}

impl Deref for Error {
    type Target = dyn StdError + Send + Sync + 'static;

    fn deref(&self) -> &Self::Target {
        &*self.head
    }
}

/// Numbers each cause where there are several, and indents its lines under it.
struct Indented<'a, 'b> {
    inner: &'a mut fmt::Formatter<'b>,
    number: Option<usize>,
    started: bool,
}

impl Write for Indented<'_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for (i, line) in s.split('\n').enumerate() {
            if !self.started {
                self.started = true;
                match self.number {
                    Some(number) => write!(self.inner, "{: >5}: ", number)?,
                    None => self.inner.write_str("    ")?,
                }
            } else if i > 0 {
                self.inner.write_char('\n')?;
                self.inner.write_str(if self.number.is_some() { "       " } else { "    " })?;
            }
            self.inner.write_str(line)?;
        }
        Ok(())
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.head)?;
        if f.alternate() {
            for cause in self.chain().skip(1) {
                write!(f, ": {}", cause)?;
            }
        }
        Ok(())
    }
}

impl Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.head)?;
        if let Some(cause) = self.head.source() {
            write!(f, "\n\nCaused by:")?;
            let multiple = cause.source().is_some();
            for (n, error) in (Chain { next: Some(cause) }).enumerate() {
                writeln!(f)?;
                let mut indented = Indented { inner: f, number: multiple.then_some(n), started: false };
                write!(indented, "{}", error)?;
            }
        }
        Ok(())
    }
}

pub trait Context<T, E> {
    fn context<C: Display + Debug + Send + Sync + 'static>(self, context: C) -> Result<T>;

    fn with_context<C: Display + Debug + Send + Sync + 'static, F: FnOnce() -> C>(self, f: F) -> Result<T>;
}

impl<T, E: Into<Error>> Context<T, E> for std::result::Result<T, E> {
    fn context<C: Display + Debug + Send + Sync + 'static>(self, context: C) -> Result<T> {
        match self {
            Ok(ok) => Ok(ok),
            Err(error) => Err(error.into().context(context)),
        }
    }

    fn with_context<C: Display + Debug + Send + Sync + 'static, F: FnOnce() -> C>(self, f: F) -> Result<T> {
        match self {
            Ok(ok) => Ok(ok),
            Err(error) => Err(error.into().context(f())),
        }
    }
}

impl<T> Context<T, std::convert::Infallible> for Option<T> {
    fn context<C: Display + Debug + Send + Sync + 'static>(self, context: C) -> Result<T> {
        match self {
            Some(some) => Ok(some),
            None => Err(Error::msg(context)),
        }
    }

    fn with_context<C: Display + Debug + Send + Sync + 'static, F: FnOnce() -> C>(self, f: F) -> Result<T> {
        match self {
            Some(some) => Ok(some),
            None => Err(Error::msg(f())),
        }
    }
}

pub mod kind {
    use super::*;

    pub struct Adhoc;
    pub trait AdhocKind: Sized {
        fn anyhow_kind(&self) -> Adhoc {
            Adhoc
        }
    }
    impl<T> AdhocKind for &T where T: ?Sized + Display + Debug + Send + Sync + 'static {}
    impl Adhoc {
        pub fn new<M: Display + Debug + Send + Sync + 'static>(self, message: M) -> Error {
            Error::msg(message)
        }
    }

    pub struct Trait;
    pub trait TraitKind: Sized {
        fn anyhow_kind(&self) -> Trait {
            Trait
        }
    }
    impl<E> TraitKind for E where E: Into<Error> {}
    impl Trait {
        pub fn new<E: Into<Error>>(self, error: E) -> Error {
            error.into()
        }
    }
}

pub mod ensure {
    use super::*;

    pub trait BothDebug {
        fn __dispatch_ensure(self, msg: &'static str) -> Error;
    }

    impl<A: Debug, B: Debug> BothDebug for (A, B) {
        fn __dispatch_ensure(self, msg: &'static str) -> Error {
            let (left, right) = (format!("{:?}", self.0), format!("{:?}", self.1));
            let short = |s: &str| s.len() <= 40 && !s.contains(' ') && !s.contains('\n');
            if short(&left) && short(&right) { Error::msg(format!("{msg} ({left} vs {right})")) } else { Error::msg(msg) }
        }
    }
}

pub mod __private {
    use super::Error;
    pub use std::format_args;

    pub mod kind {
        pub use crate::kind::{AdhocKind, TraitKind};
    }

    pub fn format_err(args: std::fmt::Arguments) -> Error {
        match args.as_str() {
            Some(message) => Error::msg(message),
            None => Error::msg(std::fmt::format(args)),
        }
    }

    pub fn must_use(error: Error) -> Error {
        error
    }

    pub fn not(condition: bool) -> bool {
        !condition
    }
}

#[macro_export]
macro_rules! anyhow {
    ($msg:literal $(,)?) => {
        $crate::__private::must_use($crate::__private::format_err($crate::__private::format_args!($msg)))
    };
    ($err:expr $(,)?) => {
        $crate::__private::must_use({
            use $crate::__private::kind::*;
            match $err {
                error => (&error).anyhow_kind().new(error),
            }
        })
    };
    ($fmt:expr, $($arg:tt)*) => {
        $crate::Error::msg(format!($fmt, $($arg)*))
    };
}

#[macro_export]
macro_rules! bail {
    ($($arg:tt)*) => {
        return Err($crate::anyhow!($($arg)*))
    };
}

#[macro_export]
macro_rules! ensure {
    ($l:ident $op:tt $r:literal) => {
        match (&$l, &$r) {
            (left, right) => {
                if !(*left $op *right) {
                    use $crate::ensure::BothDebug;
                    return Err((left, right).__dispatch_ensure(concat!("Condition failed: `", stringify!($l $op $r), "`")));
                }
            }
        }
    };
    ($cond:expr, $($arg:tt)*) => {
        if $crate::__private::not($cond) {
            return Err($crate::anyhow!($($arg)*));
        }
    };
}
