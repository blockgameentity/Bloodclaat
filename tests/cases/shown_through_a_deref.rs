// A holder with a Debug that calls what it derefs to, whose bound has types of its own: zerovec's VarZeroVec. It has to load; nothing shows one here.
use std::fmt;
use std::marker::PhantomData;
use std::ops::Deref;

trait Layout {
    type Index: Copy + fmt::Debug + PartialEq;
    type Len: Copy + fmt::Debug;
    fn index(n: usize) -> Self::Index;
    fn len(n: usize) -> Self::Len;
}

#[derive(Clone)]
struct Small;

#[derive(Clone)]
struct Large;

impl Layout for Small {
    type Index = u16;
    type Len = u8;
    fn index(n: usize) -> u16 {
        n as u16 + 1
    }
    fn len(n: usize) -> u8 {
        n as u8
    }
}

impl Layout for Large {
    type Index = u32;
    type Len = u64;
    fn index(n: usize) -> u32 {
        n as u32 + 100
    }
    fn len(n: usize) -> u64 {
        n as u64
    }
}

#[derive(Clone)]
struct Slice<T, F> {
    parts: Vec<T>,
    of: PhantomData<F>,
}

#[derive(Clone)]
enum Held<T, F> {
    Owned(Slice<T, F>),
    Kept { times: usize, inner: Slice<T, F> },
}

impl<T: Clone, F: Layout> Slice<T, F> {
    fn last(&self) -> F::Index {
        F::index(self.parts.len())
    }
    fn count(&self) -> F::Len {
        F::len(self.parts.len())
    }
}

impl<T: Clone, F: Layout> Deref for Held<T, F> {
    type Target = Slice<T, F>;
    fn deref(&self) -> &Slice<T, F> {
        match self {
            Held::Owned(inner) => inner,
            Held::Kept { inner, .. } => inner,
        }
    }
}

impl<T: fmt::Debug + Clone, F: Layout> fmt::Debug for Slice<T, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} up to {:?} of {:?}", self.parts, self.last(), self.count())
    }
}

impl<T: fmt::Debug + Clone, F: Layout> fmt::Debug for Held<T, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Slice::fmt(self, f)
    }
}

fn main() {
    let small: Held<u32, Small> = Held::Owned(Slice { parts: vec![1, 2, 3], of: PhantomData });
    let large: Held<String, Large> = Held::Kept { times: 2, inner: Slice { parts: vec!["a".to_string()], of: PhantomData } };
    println!("{:?} {:?}", large.last(), small.count());
    if let Held::Kept { times, .. } = &large {
        println!("{times}");
    }
}
