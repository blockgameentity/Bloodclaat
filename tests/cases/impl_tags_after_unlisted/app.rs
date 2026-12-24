//! An impl rustdoc does not list that is found by the trait its methods fit, then blocks copied
//! for const arguments, two of one trait: what sets those two apart is noted beside each block, which
//! has to be noted for the first one too.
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

macro_rules! reader {
    ($point:ident, $visit:path) => {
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
                type Value = Point;
                fn expecting(&self) -> String {
                    "a point".to_string()
                }
                fn visit<T: Source>(self, mut source: T) -> Result<Point, String> {
                    let mut x = self.start;
                    let mut y = self.start;
                    while let Some(name) = source.name() {
                        let field = match name.as_str() {
                            "x" => Field::X,
                            "y" => Field::Y,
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
                    Ok(Point { x, y })
                }
            }
            Visitor { start: 1 }.visit(source)
        }
    }
};
    };
}
reader!(Point, Visit);

fn main() {
    sized();
    for text in ["x x y", "y + x", "x z", ""] {
        let words = Words(text.split_whitespace().map(String::from).collect());
        match Point::read(words) {
            Ok(p) => println!("{} {}", p.x, p.y),
            Err(e) => println!("{e}"),
        }
    }
}

trait Take<T> {
    fn take(x: T) -> Self;
}

struct Sized_<const N: u32>(u32);

impl<const N: u32> Take<u8> for Sized_<N> {
    fn take(x: u8) -> Self {
        Sized_(u32::from(x) + N)
    }
}

impl<const N: u32> Take<u16> for Sized_<N> {
    fn take(x: u16) -> Self {
        Sized_(u32::from(x) * N)
    }
}

fn sized() {
    let a: Sized_<2> = Sized_(3);
    let b: Sized_<5> = Sized_(4);
    println!("{} {}", a.0, b.0);
}
