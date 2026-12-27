//! An enum over a parameter that keeps a value of its own or a `&'static` one, in a list that is taken out of its owner.
use std::sync::OnceLock;

#[derive(Debug, PartialEq)]
struct Proto {
    name: String,
    fields: Vec<u32>,
}

enum Owner<A: 'static> {
    Own(Box<A>),
    Static(&'static A),
}

impl<A: 'static> Owner<A> {
    fn new_static(a: &'static A) -> Owner<A> {
        Owner::Static(a)
    }
    fn get(&self) -> &A {
        match self {
            Owner::Own(a) => a,
            Owner::Static(a) => a,
        }
    }
}

enum Repeated {
    Numbers(Vec<u32>),
    Protos(Vec<Owner<Proto>>),
}

impl Repeated {
    fn clear(&mut self) {
        match self {
            Repeated::Numbers(_) => {
                let Repeated::Numbers(mut m) = std::mem::replace(self, Repeated::Numbers(Vec::new())) else { unreachable!() };
                m.clear();
                *self = Repeated::Numbers(m);
            }
            Repeated::Protos(m) => m.truncate(1),
        }
    }
    fn names(&self) -> String {
        match self {
            Repeated::Numbers(m) => format!("{m:?}"),
            Repeated::Protos(m) => m.iter().map(|p| format!("{}{:?}", p.get().name, p.get().fields)).collect::<Vec<_>>().join(","),
        }
    }
}

fn file() -> &'static Proto {
    static FILE: OnceLock<Proto> = OnceLock::new();
    FILE.get_or_init(|| Proto { name: "file".to_string(), fields: vec![1, 2] })
}

fn main() {
    let own = Owner::Own(Box::new(Proto { name: "own".to_string(), fields: vec![7] }));
    let mut protos = Repeated::Protos(vec![Owner::new_static(file()), own, Owner::new_static(file())]);
    println!("{}", protos.names());
    protos.clear();
    println!("{}", protos.names());
    let taken = std::mem::replace(&mut protos, Repeated::Numbers(vec![3]));
    println!("{} {}", taken.names(), protos.names());
    protos.clear();
    println!("{} {}", protos.names(), *Owner::new_static(file()).get() == *file());
}
