//! Types and impls of another crate's traits declared in a method of an impl in a `const _`, as
//! `serde_derive` writes them, which rustdoc does not list: an enum, a struct, and impls with an
//! associated type and generic methods, whose trait no `impl` line names.
use visit::{Read, Source, Visit};
struct Words(Vec<String>);

impl Source for Words {
    fn name(&mut self) -> Option<String> {
        if self.0.is_empty() { None } else { Some(self.0.remove(0)) }
    }
}

struct Point {
    x: u32,
    y: u32,
}

struct Size {
    wide: u32,
    high: u32,
}

struct Name {
    first: u32,
    last: u32,
}

enum Color {
    Red,
    Green,
}

macro_rules! reader {
    ($point:ident { $a:ident = $ka:literal, $b:ident = $kb:literal }, $start:literal, $visit:path) => {
const _: () = {
    #[automatically_derived]
    impl Read for $point {
        fn read<S: Source>(source: S) -> Result<Self, String> {
            #[doc(hidden)]
            enum Field {
                X,
                Y,
                Count(u32),
                Unknown(String),
            }
            #[doc(hidden)]
            struct Visitor {
                start: u32,
            }
            impl $visit for Visitor {
                type Value = $point;
                fn expecting(&self) -> String {
                    concat!("a ", stringify!($point)).to_string()
                }
                fn visit<T: Source>(self, mut source: T) -> Result<$point, String> {
                    let mut x = self.start;
                    let mut y = self.start;
                    while let Some(name) = source.name() {
                        let field = match name.as_str() {
                            $ka => Field::X,
                            $kb => Field::Y,
                            "+" => Field::Count(7),
                            _ => Field::Unknown(name),
                        };
                        match field {
                            Field::X => x += 1,
                            Field::Y => y += 1,
                            Field::Count(n) => y += n,
                            Field::Unknown(other) => {
                                return Err(format!("unknown field {other}, expected {}", self.expecting()));
                            }
                        }
                    }
                    Ok($point { $a: x, $b: y })
                }
            }
            Visitor { start: $start }.visit(source)
        }
    }
};
    };
}
reader!(Point { x = "x", y = "y" }, 1, Visit);
reader!(Size { wide = "w", high = "h" }, 100, Visit);
reader!(Name { first = "f", last = "l" }, 1000, Visit);

macro_rules! color {
    ($color:ident, $visit:path) => {
const _: () = {
    #[automatically_derived]
    impl Read for $color {
        fn read<S: Source>(source: S) -> Result<Self, String> {
            #[doc(hidden)]
            enum Field {
                Red,
                Green,
            }
            #[doc(hidden)]
            struct Visitor;
            impl $visit for Visitor {
                type Value = Color;
                fn expecting(&self) -> String {
                    "a color".to_string()
                }
                fn visit<T: Source>(self, mut source: T) -> Result<Color, String> {
                    let field = match source.name().as_deref() {
                        Some("red") => Field::Red,
                        Some("green") => Field::Green,
                        _ => return Err(format!("expected {}", self.expecting())),
                    };
                    Ok(match field {
                        Field::Red => Color::Red,
                        Field::Green => Color::Green,
                    })
                }
            }
            Visitor.visit(source)
        }
    }
};
    };
}
color!(Color, Visit);

fn words(text: &str) -> Words {
    Words(text.split_whitespace().map(String::from).collect())
}

fn main() {
    for text in ["x x y", "y + x", "x z", ""] {
        match Point::read(words(text)) {
            Ok(p) => println!("{} {}", p.x, p.y),
            Err(e) => println!("{e}"),
        }
    }
    for text in ["w w h", "x"] {
        match Size::read(words(text)) {
            Ok(s) => println!("{} {}", s.wide, s.high),
            Err(e) => println!("{e}"),
        }
    }
    for text in ["f l l", "w"] {
        match Name::read(words(text)) {
            Ok(n) => println!("{} {}", n.first, n.last),
            Err(e) => println!("{e}"),
        }
    }
    for text in ["green", "red", "blue"] {
        match Color::read(words(text)) {
            Ok(Color::Red) => println!("is red"),
            Ok(Color::Green) => println!("is green"),
            Err(e) => println!("{e}"),
        }
    }
}
