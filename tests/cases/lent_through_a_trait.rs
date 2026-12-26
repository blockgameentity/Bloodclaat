//! A trait that lends out `&B`, `B` a parameter: implemented for numbers, which Blood cannot lend, texts, lists and structs.
pub trait Lend<B: ?Sized> { fn lend(&self) -> &B; }
macro_rules! reflexive { ($($t:ty),*) => { $(impl Lend<$t> for $t { fn lend(&self) -> &$t { self } })* } }
reflexive!(str, u8, i32, u64, char, [u8]);
impl Lend<str> for String { fn lend(&self) -> &str { self } }
impl Lend<[u8]> for Vec<u8> { fn lend(&self) -> &[u8] { self } }
struct Big(u32);
impl Lend<[u8; 4]> for [Big; 1] { fn lend(&self) -> &[u8; 4] { if self[0].0 > 1 { &[1, 2, 3, 4] } else { &[0; 4] } } }
#[derive(Clone, Debug, PartialEq)] struct Name { text: String, n: u32 }
struct Tag { of: Name }
impl Lend<Name> for Name { fn lend(&self) -> &Name { self } }
impl Lend<Name> for Tag { fn lend(&self) -> &Name { &self.of } }
fn both<T, A: Lend<T>, B: Lend<T>>(a: A, b: B) -> bool where T: PartialEq { let x = a.lend(); let y = b.lend(); x == y }
/// As rand has it: a blanket for each type that can be drawn, and one for references to it.
pub trait Drawn: Sized { fn least() -> Self; }
impl Drawn for i16 { fn least() -> i16 { -5 } }
impl Drawn for f64 { fn least() -> f64 { 0.5 } }
pub trait Given<B> { fn given(&self) -> &B; }
impl<B: Drawn> Given<B> for B { fn given(&self) -> &B { self } }
fn above<A: Given<i16>>(a: A) -> i32 { *a.given() as i32 - i16::least() as i32 }
fn half<A: Given<f64>>(a: A) -> f64 { *a.given() / 2.0 + f64::least() }
fn main() {
    println!("{} {}", above(7i16), half(3.0));
    let name = Name { text: "a".to_string(), n: 3 };
    println!("{} {}", name.lend().text, Tag { of: name.clone() }.lend().n);
    println!("{} {}", both::<i32, _, _>(3, 3), both::<Name, _, _>(name.clone(), Tag { of: name }));
    println!("{} {}", Lend::<u8>::lend(&3u8), Lend::<u8>::lend(&4u8));
    println!("{} {}", Lend::<str>::lend("abc"), Lend::<str>::lend(&String::from("hello")));
    let n: &i32 = 7i32.lend(); let c: &char = 'q'.lend(); let u: &u64 = 9u64.lend();
    println!("{n} {c} {u}");
    let own = vec![1u8, 2]; let v: &[u8] = own.lend(); println!("{v:?}");
    let big = [Big(5)]; let a: &[u8; 4] = big.lend(); println!("{a:?}");
}
