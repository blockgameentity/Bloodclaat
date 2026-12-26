//! A value put behind an `Arc` or `Rc` of `dyn Any` by its type and taken out by a type asked for,
//! as clap keeps what an argument was parsed to: `String` and `PathBuf` are text both, and only the
//! one that was put in comes out.
use std::any::Any;
use std::ffi::OsString;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone)]
struct Value {
    inner: Arc<dyn Any + Send + Sync>,
}

impl Value {
    fn new<V: Any + Clone + Send + Sync + 'static>(inner: V) -> Self {
        Value { inner: Arc::new(inner) }
    }

    fn into_typed<T: Any + Clone + Send + Sync>(self) -> Result<T, Self> {
        let value = Arc::downcast::<T>(self.inner).map_err(|inner| Self { inner })?;
        Ok(Arc::try_unwrap(value).unwrap_or_else(|arc| (*arc).clone()))
    }
}

fn taken<T: Any + Clone + Send + Sync + 'static>(value: Value) -> T {
    value.into_typed().unwrap_or_else(|_| panic!("another type"))
}

fn first<T: Any + Clone + Send + Sync + 'static>(values: Vec<Value>) -> Option<T> {
    values.into_iter().map(taken).next()
}

fn shared<T: Any + Clone>(value: Rc<dyn Any>) -> Option<T> {
    value.downcast::<T>().ok().map(|held| (*held).clone())
}

pub fn run() -> String {
    let path = Value::new(PathBuf::from("a/b"));
    let text = Value::new(String::from("c"));
    let mut out = String::new();
    out.push_str(&format!("{:?}\n", first::<PathBuf>(vec![path.clone()])));
    out.push_str(&format!("{:?}\n", first::<String>(vec![text.clone(), text.clone()])));
    out.push_str(&format!("{:?}\n", first::<u8>(vec![Value::new(3u8)])));
    out.push_str(&format!("{} {}\n", path.clone().into_typed::<String>().is_ok(), path.into_typed::<OsString>().is_ok()));
    out.push_str(&format!("{} {}\n", text.clone().into_typed::<PathBuf>().is_ok(), text.into_typed::<String>().is_ok()));
    let kept: Rc<dyn Any> = Rc::new(PathBuf::from("d"));
    out.push_str(&format!("{:?} {:?}\n", shared::<PathBuf>(kept.clone()), shared::<String>(kept)));
    out
}
