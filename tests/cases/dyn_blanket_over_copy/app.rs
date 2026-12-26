//! A generic parser over a type with names, made once per type and kept as a `dyn` of a trait that
//! a blanket over another trait gives it, as clap's `EnumValueParser` behind `AnyValueParser`: the
//! two traits name a method alike, and one of the methods needs effects.
use parsing::{AnyParser, EnumParser, Named};
use std::marker::PhantomData;

#[derive(Clone, Debug)]
enum Color {
    Red,
    Green,
}

#[derive(Clone, Debug)]
enum Size {
    Small,
    Large,
}

impl Named for Color {
    fn all() -> &'static [Self] {
        &[Color::Red, Color::Green]
    }

    fn label(&self) -> &'static str {
        match self {
            Color::Red => "red",
            Color::Green => "green",
        }
    }
}

impl Named for Size {
    fn all() -> &'static [Self] {
        &[Size::Small, Size::Large]
    }

    fn label(&self) -> &'static str {
        match self {
            Size::Small => "small",
            Size::Large => "large",
        }
    }
}

fn parsers() -> Vec<Box<dyn AnyParser>> {
    let colors: EnumParser<Color> = EnumParser(PhantomData);
    let sizes: EnumParser<Size> = EnumParser(PhantomData);
    vec![Box::new(colors), Box::new(sizes)]
}

fn main() {
    for parser in parsers() {
        println!("{}", parser.count());
        println!("{}", parser.told("green"));
    }
    let direct: EnumParser<Size> = EnumParser(PhantomData);
    println!("{}", AnyParser::parse_typed(&direct, "small"));
    println!("{}", AnyParser::parse_again(&direct, "large"));
    println!("{direct:?}");
}
