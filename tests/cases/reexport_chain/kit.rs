pub struct Element {
    pub size: u32,
}

impl Element {
    pub fn new(size: u32) -> Self {
        Element { size }
    }
}

pub trait Shown {
    fn show(&self) -> String;
}

impl Shown for Element {
    fn show(&self) -> String {
        format!("element {}", self.size)
    }
}

pub mod layout {
    pub struct Node(pub u32);
}

pub const WIDEST: u32 = 80;

pub fn element() -> Element {
    Element::new(3)
}
