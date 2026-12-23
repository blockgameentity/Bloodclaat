// A function item given where a type is wanted, as `syn` takes `Token![..]`: the value holds
// nothing, and its type picks the implementation through `impl<F: FnOnce..> Peek for F`.
#![allow(non_snake_case)]
pub trait Token {
    fn peek(n: u8) -> bool;
}
pub trait Peek {
    type Token: Token;
}
#[derive(Clone, Copy)]
pub struct Marker;
impl<F: Copy + FnOnce(Marker) -> T, T: Token> Peek for F {
    type Token = T;
}
pub struct And {}
impl Token for And {
    fn peek(n: u8) -> bool {
        n == 1
    }
}
pub fn And(_m: Marker) -> And {
    And {}
}
fn peek<T: Peek>(_t: T, n: u8) -> bool {
    T::Token::peek(n)
}
fn apply<F: Fn(u8) -> u8>(f: F, n: u8) -> u8 {
    twice(f, n)
}
fn twice<F: Fn(u8) -> u8>(f: F, n: u8) -> u8 {
    f(f(n))
}
pub struct Cursor {
    at: u8,
}
impl Cursor {
    fn sees<T: Peek>(&self, t: T) -> bool {
        peek(t, self.at)
    }
}
pub struct Or {}
impl Token for Or {
    fn peek(n: u8) -> bool {
        n == 2
    }
}
pub fn Or<S>(_s: S) -> Or {
    Or {}
}
pub fn run() -> String {
    let c = Cursor { at: 2 };

    let k = 3u8;
    format!("{} {} {} {} {}", c.sees(And), c.sees(Or::<Marker>), peek(And, 1), peek(And, 2), apply(|x| x + k, 1))
}
