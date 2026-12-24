//! A trait's associated type is the struct that holds it, as an interpreter's table of functions
//! handed back to them: written out, the struct's type would have no end.
//@ gap: an associated type that leads back to the struct it is a parameter of

pub trait DataT {
    type Data: Clone;
}

pub struct Lut<D: DataT> {
    pub size: u32,
    pub data: Option<D::Data>,
}

pub struct Looped;

impl DataT for Looped {
    type Data = std::rc::Rc<Lut<Looped>>;
}

fn size(lut: &Lut<Looped>) -> u32 {
    lut.size + lut.data.as_ref().map_or(0, |inner| inner.size)
}

pub fn run() -> String {
    let inner = std::rc::Rc::new(Lut::<Looped> { size: 2, data: None });
    let outer = Lut::<Looped> { size: 1, data: Some(inner) };
    format!("{}", size(&outer))
}
