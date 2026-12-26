use std::any::Any;
use std::sync::{Arc, Mutex};

// A user's data behind `dyn Any` with locks in it, as wayland's objects carry theirs.
#[derive(Default)]
struct TextInner {
    commit: Option<String>,
    count: u32,
}

struct TextData {
    inner: Mutex<TextInner>,
}

struct KeyData {
    window: Mutex<Option<u32>>,
    seat: Arc<Mutex<String>>,
}

struct Proxy<U> {
    udata: U,
}

impl<U: 'static> Proxy<U> {
    fn data_as_any(&self) -> &dyn Any {
        &self.udata
    }
}

fn typed<U: 'static>(object: &dyn Any) -> Option<&U> {
    object.downcast_ref::<U>()
}

fn count(object: &dyn Any) {
    if let Some(text) = object.downcast_ref::<TextData>() {
        text.inner.lock().unwrap().count += 10;
    }
    println!("{} {}", object.is::<TextData>(), object.is::<KeyData>());
}

fn main() {
    let text = Proxy { udata: TextData { inner: Mutex::new(TextInner::default()) } };
    let seat = Arc::new(Mutex::new("seat".to_string()));
    let key = Proxy { udata: KeyData { window: Mutex::new(None), seat: seat.clone() } };
    for word in ["one", "two"] {
        let found = typed::<TextData>(text.data_as_any()).unwrap();
        let mut inner = found.inner.lock().unwrap();
        inner.commit = Some(word.to_string());
        inner.count += 1;
    }
    count(text.data_as_any());
    count(key.data_as_any());
    if let Some(found) = typed::<KeyData>(key.data_as_any()) {
        *found.window.lock().unwrap() = Some(7);
        found.seat.lock().unwrap().push('0');
    }
    println!("{}", typed::<KeyData>(text.data_as_any()).is_none());
    println!("{}", Arc::strong_count(&seat));
    println!("{:?}", key.udata.window.lock().unwrap());
    drop(key);
    println!("{} {}", Arc::strong_count(&seat), seat.lock().unwrap());
    let inner = text.udata.inner.lock().unwrap();
    println!("{:?} {}", inner.commit, inner.count);
}
