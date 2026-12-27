// Wrappers that hand on what is found by its type, as aws-smithy-runtime-api's.
use std::any::Any;
use std::fmt::Debug;

#[derive(Default)]
pub(crate) struct Extensions {
    inner: found::Extensions,
}
impl Extensions {
    pub(crate) fn get<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.inner.get::<T>()
    }
}
#[derive(Default)]
pub struct Response {
    extensions: Extensions,
}
impl Response {
    pub fn extension<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.extensions.get::<T>()
    }
    pub fn add_extension<T: Clone + Send + Sync + 'static>(&mut self, v: T) {
        self.extensions.inner.insert(v);
    }
}
#[derive(Debug)]
pub struct Erased {
    field: Box<dyn Any + Send + Sync>,
}
impl Erased {
    pub fn new<T: Debug + Send + Sync + 'static>(v: T) -> Self {
        Erased { field: Box::new(v) }
    }
    pub fn downcast_ref<T: Debug + Send + Sync + 'static>(&self) -> Option<&T> {
        self.field.downcast_ref()
    }
}
#[derive(Debug)]
pub struct Error(Erased);
impl Error {
    pub fn erase<T: Debug + Send + Sync + 'static>(v: T) -> Self {
        Error(Erased::new(v))
    }
    pub fn downcast_ref<T: Debug + Send + Sync + 'static>(&self) -> Option<&T> {
        self.0.downcast_ref()
    }
}
pub struct Failed {
    pub err: Option<Error>,
}
impl Failed {
    pub fn as_operation_error(&self) -> Option<&Error> {
        match &self.err {
            Some(e) => Some(e),
            _ => None,
        }
    }
}
pub struct Context {
    pub response: Option<Response>,
    pub out: Option<Result<u32, Failed>>,
}
impl Context {
    pub fn response(&self) -> Option<&Response> {
        self.response.as_ref()
    }
    pub fn output_or_error(&self) -> Option<Result<&u32, &Failed>> {
        self.out.as_ref().map(Result::as_ref)
    }
}
