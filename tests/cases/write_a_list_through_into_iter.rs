// A provided method that goes over any `IntoIterator`, as serde's `collect_seq` and `collect_map`.
use std::collections::BTreeMap;

macro_rules! tri {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(e) => return Err(e),
        }
    };
}

trait Written {
    fn write<W: Writer>(&self, w: W) -> Result<W::Ok, W::Error>;
}

trait Writer: Sized {
    type Ok;
    type Error;
    type List: ListWriter<Ok = Self::Ok, Error = Self::Error>;
    fn number(self, n: u32) -> Result<Self::Ok, Self::Error>;
    fn text(self, s: &str) -> Result<Self::Ok, Self::Error>;
    fn list(self, len: Option<usize>) -> Result<Self::List, Self::Error>;
    fn collect_list<I>(self, iter: I) -> Result<Self::Ok, Self::Error>
    where
        I: IntoIterator,
        <I as IntoIterator>::Item: Written,
    {
        let mut iter = iter.into_iter();
        let mut list = tri!(self.list(len_hint(&iter)));
        tri!(iter.try_for_each(|item| list.element(&item)));
        list.end()
    }
    fn collect_pairs<K, V, I>(self, iter: I) -> Result<Self::Ok, Self::Error>
    where
        K: Written,
        V: Written,
        I: IntoIterator<Item = (K, V)>,
    {
        let mut iter = iter.into_iter();
        let mut list = tri!(self.list(len_hint(&iter)));
        tri!(iter.try_for_each(|(key, value)| list.pair(&key, &value)));
        list.end()
    }
}

trait ListWriter {
    type Ok;
    type Error;
    fn element<T: ?Sized + Written>(&mut self, value: &T) -> Result<(), Self::Error>;
    fn pair<K: ?Sized + Written, V: ?Sized + Written>(&mut self, key: &K, value: &V) -> Result<(), Self::Error> {
        tri!(self.element(key));
        self.element(value)
    }
    fn mark(&self, n: u8) -> char {
        static MARKS: [u8; 4] = *b"<|>.";
        MARKS[(n & 3) as usize] as char
    }
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

fn len_hint<I>(iter: &I) -> Option<usize>
where
    I: Iterator,
{
    match iter.size_hint() {
        (lo, Some(hi)) if lo == hi => Some(lo),
        _ => None,
    }
}

macro_rules! number_impl {
    ($ty:ident $($cast:tt)*) => {
        impl Written for $ty {
            fn write<W: Writer>(&self, w: W) -> Result<W::Ok, W::Error> {
                w.number(*self $($cast)*)
            }
        }
    };
}

number_impl!(u32);
number_impl!(usize as u32);
number_impl!(u64 as u32 + 1);

impl Written for str {
    fn write<W: Writer>(&self, w: W) -> Result<W::Ok, W::Error> {
        w.text(self)
    }
}

impl Written for String {
    fn write<W: Writer>(&self, w: W) -> Result<W::Ok, W::Error> {
        w.text(self)
    }
}

macro_rules! deref_impl {
    (<$($desc:tt)+) => {
        impl <$($desc)+ {
            fn write<W: Writer>(&self, w: W) -> Result<W::Ok, W::Error> {
                (**self).write(w)
            }
        }
    };
}

deref_impl! { <'a, T> Written for &'a T where T: ?Sized + Written }
deref_impl! { <'a, T> Written for &'a mut T where T: ?Sized + Written }

impl<T: Written> Written for Vec<T> {
    fn write<W: Writer>(&self, w: W) -> Result<W::Ok, W::Error> {
        w.collect_list(self)
    }
}

impl<T: Written> Written for [T] {
    fn write<W: Writer>(&self, w: W) -> Result<W::Ok, W::Error> {
        w.collect_list(self)
    }
}

impl<K: Written, V: Written> Written for BTreeMap<K, V> {
    fn write<W: Writer>(&self, w: W) -> Result<W::Ok, W::Error> {
        w.collect_pairs(self)
    }
}

struct Text {
    out: Vec<u8>,
    most: u32,
}

struct Listing<'a> {
    to: &'a mut Text,
    first: bool,
}

impl<'a> Writer for &'a mut Text {
    type Ok = ();
    type Error = String;
    type List = Listing<'a>;
    fn number(self, n: u32) -> Result<(), String> {
        if n > self.most {
            return Err(format!("{} is too large", n));
        }
        self.out.extend_from_slice(n.to_string().as_bytes());
        Ok(())
    }
    fn text(self, s: &str) -> Result<(), String> {
        self.out.extend_from_slice(s.as_bytes());
        Ok(())
    }
    fn list(self, len: Option<usize>) -> Result<Listing<'a>, String> {
        self.out.extend_from_slice(format!("{:?}[", len).as_bytes());
        Ok(Listing { to: self, first: true })
    }
}

impl<'a> ListWriter for Listing<'a> {
    type Ok = ();
    type Error = String;
    fn element<T: ?Sized + Written>(&mut self, value: &T) -> Result<(), String> {
        if !self.first {
            self.to.out.push(b',');
        }
        self.first = false;
        value.write(&mut *self.to)
    }
    fn end(self) -> Result<(), String> {
        let mark = self.mark(6);
        self.to.out.push(mark as u8);
        Ok(())
    }
}

fn show<T: ?Sized + Written>(value: &T) {
    let mut text = Text { out: Vec::new(), most: 1000 };
    let done = value.write(&mut text);
    println!("{:?} {}", done, String::from_utf8(text.out).unwrap());
}

fn main() {
    show(&vec![1u32, 2, 3]);
    show(&Vec::<u32>::new());
    show(&vec![vec![1u32], vec![], vec![4, 5]]);
    show(&[7u32, 8][..]);
    show(&vec![1u32, 5000, 3]);
    show(&vec![&1u32, &2]);
    let three = vec![&3u32];
    show(&&three);
    show(&vec![1usize, 2]);
    show(&vec![1u64, 2]);
    show(&vec!["a", "b"]);
    show(&vec![String::from("c")]);
    let mut map = BTreeMap::new();
    map.insert(4u32, vec![1u32, 2]);
    map.insert(3, vec![]);
    show(&map);
    map.insert(2000, vec![9]);
    show(&map);
}
