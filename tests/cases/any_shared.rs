use std::any::Any;
use std::sync::Arc;

#[derive(Clone, Debug)]
struct Seat(u32);

struct Proxy {
    data: Option<Arc<dyn Any + Send + Sync>>,
}

trait Data {
    fn data<U: Send + Sync + Clone + 'static>(&self) -> Option<&U>;
}

impl Data for Proxy {
    fn data<U: Send + Sync + Clone + 'static>(&self) -> Option<&U> {
        self.data.as_ref().and_then(|arc| arc.downcast_ref::<U>())
    }
}

pub fn run() -> String {
    let seat = Proxy { data: Some(Arc::new(Seat(7))) };
    let count = Proxy { data: Some(Arc::new(5u64)) };
    let none = Proxy { data: None };
    let all = [&seat, &count, &none];
    let mut out = String::new();
    for p in all {
        out.push_str(&format!("{:?} {:?} {}\n", p.data::<Seat>(), p.data::<u64>(), p.data.is_some()));
    }
    out
}
