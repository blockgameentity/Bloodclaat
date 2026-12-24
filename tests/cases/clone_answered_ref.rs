//! `clone` of the reference a call answers, kept in a value of its own.
#[derive(Clone)]
pub struct Backend {
    name: String,
    serial: u32,
}

pub trait Proxy {
    fn backend(&self) -> &Backend;
}

pub struct Object {
    backend: Backend,
}

impl Proxy for Object {
    fn backend(&self) -> &Backend {
        &self.backend
    }
}

pub struct Weak {
    backend: Backend,
    id: u32,
}

fn downgrade<P: Proxy>(p: &P) -> Weak {
    Weak { backend: p.backend().clone(), id: p.backend().serial }
}

fn main() {
    let o = Object { backend: Backend { name: "wl".to_string(), serial: 4 } };
    let mut w = downgrade(&o);
    w.backend.name.push_str("-copy");
    let mut again = Proxy::backend(&o).clone();
    again.serial += 1;
    println!("{} {} {}", w.backend.name, w.id, again.serial);
    println!("{} {}", o.backend.name, o.backend.serial);
}
