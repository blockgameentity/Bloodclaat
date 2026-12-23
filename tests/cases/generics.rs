//! Generic functions and types: copies and moves through parameters, bounds, explicit type
//! arguments, `impl Trait` arguments and generic aliases.
use std::marker::PhantomData;

/// Two of a kind.
#[derive(Clone, Copy, PartialEq)]
pub struct Pair<T> {
    pub a: T,
    pub b: T,
}

impl<T: Copy + PartialOrd> Pair<T> {
    pub fn max(&self) -> T {
        if self.a > self.b { self.a } else { self.b }
    }

    pub fn swapped(mut self) -> Pair<T> {
        let first = self.a;
        self.a = self.b;
        self.b = first;
        self
    }
}

impl<T: Clone> Pair<T> {
    pub fn twice(a: T) -> Self {
        Pair { a: a.clone(), b: a }
    }

    pub fn first(&self) -> T {
        self.a.clone()
    }
}

pub enum Either<L, R> {
    Left(L),
    Right(R),
}

impl<L: Clone, R> Either<L, R> {
    pub fn left(&self) -> Option<L> {
        match self {
            Either::Left(l) => Some(l.clone()),
            Either::Right(_) => None,
        }
    }

    pub fn is_right(&self) -> bool {
        matches!(self, Either::Right(_))
    }
}

pub struct Id<T> {
    n: u32,
    of: PhantomData<T>,
}

impl<T> Id<T> {
    pub fn new(n: u32) -> Self {
        Id { n, of: PhantomData }
    }
}

pub struct User;

pub struct Stack<T> {
    items: Vec<T>,
}

impl<T: Clone> Stack<T> {
    pub fn new() -> Stack<T> {
        Stack { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn top(&self) -> T {
        self.items[self.items.len() - 1].clone()
    }
}

type Row<T> = Vec<Pair<T>>;

pub struct Table {
    rows: Row<u32>,
}

fn id<T>(x: T) -> T {
    x
}

fn same<T>(a: &T, b: &T) -> bool
where
    T: PartialEq,
{
    a == b
}

fn both<T: Clone>(x: &T) -> (T, T) {
    (x.clone(), x.clone())
}

fn count<T>() -> u32 {
    7
}

fn pick<T: Copy>(v: &[T], i: usize) -> T {
    v[i]
}

/// Bounds a `where` clause adds to the parameters of the `impl` and to an associated type.
pub struct Boxed<S: Source>(S);

pub trait Source {
    type Item;
    fn item(&self) -> Self::Item;
}

pub struct Seven;

impl Source for Seven {
    type Item = u32;
    fn item(&self) -> u32 {
        7
    }
}

impl<S: Source> Boxed<S> {
    fn show(&self) -> String
    where
        S::Item: std::fmt::Debug,
    {
        format!("{:?}", self.0.item())
    }
}

impl<L, R> Either<L, R> {
    fn describe_left(&self) -> String
    where
        L: std::fmt::Display,
    {
        match self {
            Either::Left(l) => format!("left {l}"),
            Either::Right(_) => String::from("right"),
        }
    }
}

use std::io::Result as Done;

/// A trait whose signature names `io::Result`, and a set with a hasher of its own.
pub trait Sink {
    fn accept(&mut self, n: u32) -> std::io::Result<u32>;
    /// The same alias by another name.
    fn peek(&self) -> Done<u32>;
}

pub struct Total(u32);

impl Sink for Total {
    fn accept(&mut self, n: u32) -> std::io::Result<u32> {
        self.0 += n;
        Ok(self.0)
    }
    fn peek(&self) -> Done<u32> {
        Ok(self.0)
    }
}

type Fixed = std::hash::BuildHasherDefault<std::collections::hash_map::DefaultHasher>;

fn distinct(v: &[u32]) -> usize {
    let mut seen: std::collections::HashSet<u32, Fixed> = Default::default();
    for x in v {
        seen.insert(*x);
    }
    seen.len()
}

/// Derives on fields Blood has no impl for: an array has no `Default`, a slice no `Show`.
#[derive(Default, Debug, PartialEq)]
pub struct Words {
    inline: [u32; 4],
    len: u64,
}

#[derive(Debug)]
pub struct Held {
    words: &'static [u8],
}

pub fn run() -> String {
    let p = Pair { a: 3u32, b: 9 };
    let q = p.swapped();
    let r = p;
    let mut out = format!("{} {} {} {} {}\n", p.max(), q.a, q.b, r.a, same(&p.a, &q.b));

    let s = Pair::twice(String::from("ab"));
    let (x, y) = both(&s.first());
    out.push_str(&format!("{} {} {} {}\n", s.b, x, y, same(&x, &y)));

    let e: Either<u32, String> = Either::Left(5);
    let f: Either<u32, String> = Either::Right(String::from("no"));
    out.push_str(&format!("{} {} {} {}\n", e.left().unwrap_or(0), f.left().unwrap_or(1), e.is_right(), f.is_right()));

    let mut st = Stack::new();
    st.push(id(4u8));
    st.push(id(250));
    out.push_str(&format!("{} {} {}\n", st.len(), st.top().wrapping_add(10), count::<String>()));

    let user: Id<User> = Id::new(12);
    let t = Table { rows: vec![p, q] };
    out.push_str(&format!("{} {} {}\n", user.n, pick(&[10i64, -20], 1), t.rows[1].a));
    let _ = user.of;
    out.push_str(&format!("{} {} {}\n", Boxed(Seven).show(), e.describe_left(), f.describe_left()));
    let mut total = Total(1);
    let a = total.accept(2).unwrap_or(0);
    let b = total.accept(3).unwrap_or(0);
    let c = total.peek().unwrap_or(0);
    out.push_str(&format!("{a} {b} {c} {}\n", distinct(&[4, 4, 5])));
    let w = Words::default();
    let held = Held { words: b"ab" };
    out.push_str(&format!("{w:?} {} {held:?}\n", w == Words::default()));
    out
}
