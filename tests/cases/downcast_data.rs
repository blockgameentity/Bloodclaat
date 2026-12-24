use std::any::{Any, TypeId};
use std::rc::Rc;
use std::sync::Arc;

trait ObjectData {
    fn data_as_any(&self) -> &dyn Any;
}

struct Numbered {
    udata: u32,
}

impl ObjectData for Numbered {
    fn data_as_any(&self) -> &dyn Any {
        &self.udata
    }
}

struct Named {
    udata: Name,
}

impl ObjectData for Named {
    fn data_as_any(&self) -> &dyn Any {
        &self.udata
    }
}

struct Uninit;

impl ObjectData for Uninit {
    fn data_as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Debug, Clone)]
struct Name(u32);

struct Wrap<T>(T);

struct Holder {
    data: Option<Arc<dyn ObjectData>>,
}

trait Proxy {
    fn data<U: 'static>(&self) -> Option<&U>;
}

impl Proxy for Holder {
    fn data<U: 'static>(&self) -> Option<&U> {
        self.data.as_ref().and_then(|arc| arc.data_as_any().downcast_ref::<U>())
    }
}

fn show(h: &Holder) {
    println!("{:?} {:?} {}", h.data::<u32>(), h.data::<Name>(), h.data::<Uninit>().is_some());
}

fn hold<T: 'static>(v: T) -> Box<dyn Any> {
    Box::new(v)
}

fn kind(a: &dyn Any) {
    println!(
        "{} {} {} {} {} {}",
        a.is::<u64>(),
        a.is::<usize>(),
        a.is::<String>(),
        a.is::<&str>(),
        a.is::<Wrap<u8>>(),
        a.is::<Wrap<u16>>()
    );
    println!(
        "{} {} {} {}",
        a.type_id() == TypeId::of::<u64>(),
        a.type_id() == TypeId::of::<usize>(),
        a.type_id() == TypeId::of::<Wrap<u8>>(),
        a.type_id() == TypeId::of::<Box<u64>>()
    );
    println!("{:?} {:?}", a.downcast_ref::<u64>(), a.downcast_ref::<Box<u64>>());
}

// Blood writes each of these pairs alike.
fn alike(a: &dyn Any) {
    println!("{} {}", a.is::<Vec<u8>>(), a.is::<Box<[u8]>>());
    println!("{} {}", a.is::<String>(), a.is::<std::path::PathBuf>());
    println!("{} {} {}", a.is::<Box<str>>(), a.is::<Arc<u32>>(), a.is::<Rc<u32>>());
    println!("{} {}", a.is::<u32>(), a.is::<std::num::NonZeroU32>());
}

fn is_boxed<T: 'static>(a: &dyn Any) -> bool {
    a.is::<Box<T>>()
}

fn take(a: Box<dyn Any>) {
    match a.downcast::<Name>() {
        Ok(n) => println!("name {}", n.0),
        Err(other) => match other.downcast::<u32>() {
            Ok(n) => println!("number {n}"),
            Err(rest) => println!("neither {}", rest.is::<String>()),
        },
    }
}

fn main() {
    show(&Holder { data: Some(Arc::new(Numbered { udata: 5 })) });
    show(&Holder { data: Some(Arc::new(Named { udata: Name(8) })) });
    show(&Holder { data: Some(Arc::new(Uninit)) });
    show(&Holder { data: None });
    kind(&1u64);
    kind(&1usize);
    kind(&String::from("x"));
    kind(&"x");
    kind(&Wrap(1u8));
    kind(&Wrap(1u16));
    let boxed: Box<u64> = Box::new(3);
    kind(&boxed);
    let bytes: Box<[u8]> = vec![1, 2].into_boxed_slice();
    alike(&bytes);
    alike(&vec![1u8]);
    alike(&std::path::PathBuf::from("p"));
    alike(&String::from("s"));
    let text: Box<str> = String::from("t").into_boxed_str();
    alike(&text);
    alike(&Arc::new(1u32));
    alike(&Rc::new(1u32));
    alike(&1u32);
    alike(&std::num::NonZeroU32::new(1).unwrap());
    println!("{} {}", is_boxed::<u32>(&1u32), is_boxed::<u32>(&Box::new(1u32)));
    take(hold(Name(2)));
    take(hold(7u32));
    take(hold(String::from("s")));
}
