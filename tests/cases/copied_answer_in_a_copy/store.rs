// A generic copy whose closure ends in a method that answers a copy of what it lends, whose body
// the step that writes copies has to keep, as clap's ArgMatches::try_get_one over MatchedArg::first.
use std::any::Any;
use std::sync::Arc;

#[derive(Clone)]
pub struct Value(Arc<dyn Any + Send + Sync>);

impl Value {
    pub fn new<T: Send + Sync + 'static>(t: T) -> Value {
        Value(Arc::new(t))
    }

    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.0.downcast_ref::<T>()
    }
}

pub struct Matched {
    pub vals: Vec<Vec<Value>>,
}

impl Matched {
    pub fn first(&self) -> Option<&Value> {
        self.vals.iter().flatten().next()
    }
}

pub struct Matches {
    pub args: Vec<Matched>,
}

impl Matches {
    pub fn try_get_one<T: Clone + 'static>(&self, at: usize) -> Option<T> {
        let arg = self.args.get(at);
        let value = match arg.and_then(|a| a.first()) {
            Some(value) => value,
            None => return None,
        };
        value.downcast_ref::<T>().cloned()
    }
}
