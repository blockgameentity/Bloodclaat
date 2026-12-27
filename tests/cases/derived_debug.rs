// A derived `Debug` whose fields each have their own is a derive in Blood too; the others are written
// out: `{:?}` and `{:#?}` print the same either way.
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mode {
    Plain,
    Sized(u32),
    Both(i64, bool),
    Named { width: u8, r#type: char },
    Bare {},
}

#[derive(Debug, Clone, Default)]
struct Leaf {
    name: String,
    raw: Vec<u8>,
    sum: [u8; 4],
    r#type: Option<u64>,
}

#[derive(Debug)]
struct Pair(u8, String);

#[derive(Debug)]
struct Unit;

#[derive(Debug)]
struct Empty {}

#[derive(Debug)]
struct Lent<'a> {
    text: &'a str,
    bytes: &'a [u8],
    leaf: &'a Leaf,
}

#[derive(Debug)]
struct Page<T> {
    items: Vec<T>,
    last: Option<T>,
}

#[derive(Debug)]
struct Book<T: Clone> {
    page: Page<T>,
}

struct ByHand(u8);

impl fmt::Debug for ByHand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}\n{}>", self.0, self.0)
    }
}

#[derive(Debug)]
struct Holds {
    hand: ByHand,
    count: Cell<u32>,
    list: RefCell<Vec<u8>>,
    map: BTreeMap<String, Mode>,
    pair: (u8, String),
    ratio: f32,
    letter: char,
}

trait Shape: fmt::Debug {
    fn area(&self) -> u32;
}

#[derive(Debug)]
struct Square {
    side: u32,
}

impl Shape for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
}

#[derive(Debug)]
struct Drawing {
    shape: Box<dyn Shape>,
}

#[derive(Debug)]
enum Tree {
    Leaf(Leaf),
    Node(Box<Tree>, Vec<Tree>),
}

mod other {
    #[derive(Debug)]
    pub struct Leaf {
        pub f0: u8,
    }
}

fn both<T: fmt::Debug>(x: &T) {
    println!("{:?}", x);
    println!("{:#?}", x);
}

fn main() {
    for mode in [Mode::Plain, Mode::Sized(4), Mode::Both(-1, true), Mode::Named { width: 3, r#type: '\'' }, Mode::Bare {}] {
        both(&mode);
    }
    let leaf = Leaf { name: "a \"b\"\n".to_string(), raw: vec![1, 2], sum: [9, 8, 7, 6], r#type: Some(5) };
    both(&leaf);
    both(&Leaf::default());
    both(&Pair(1, "x".to_string()));
    both(&Unit);
    both(&Empty {});
    both(&Lent { text: "t", bytes: &[1, 2, 3], leaf: &leaf });
    both(&Page { items: vec![Some(1u8), None], last: None });
    both(&Book { page: Page { items: vec!["a".to_string()], last: Some("z".to_string()) } });
    let mut map = BTreeMap::new();
    map.insert("k".to_string(), Mode::Sized(1));
    let holds = Holds { hand: ByHand(2), count: Cell::new(7), list: RefCell::new(vec![1]), map, pair: (1, "p".to_string()), ratio: 1.0, letter: 'c' };
    println!("{:?}", holds);
    println!("{:#?}", holds);
    let drawing = Drawing { shape: Box::new(Square { side: 3 }) };
    println!("{:?} {}", drawing, drawing.shape.area());
    println!("{:#?}", drawing);
    both(&Tree::Node(Box::new(Tree::Leaf(leaf.clone())), vec![Tree::Leaf(Leaf::default())]));
    both(&other::Leaf { f0: 1 });
    println!("{:>8?}|{:04?}|{:x?}", Mode::Plain, Mode::Sized(4), leaf.raw);
}
