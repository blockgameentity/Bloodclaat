// A default method whose `where` asks more of `Self` than its trait does: a type that has the trait
// need not have the method, and one that has it may have what is asked by a blanket.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tag(u8);

trait FixedTag {
    const TAG: Tag;
}

trait Sequence {}

impl<T: Sequence> FixedTag for T {
    const TAG: Tag = Tag(0x30);
}

trait Tagged {
    fn tag(&self) -> Tag;
}

impl<T: FixedTag> Tagged for T {
    fn tag(&self) -> Tag {
        T::TAG
    }
}

#[derive(Debug)]
struct Header {
    tag: Tag,
    len: usize,
}

trait EncodeValue {
    fn value_len(&self) -> usize;

    fn header(&self) -> Result<Header, String>
    where
        Self: Tagged,
    {
        let len = self.value_len();
        if len > 9 {
            return Err(format!("{:?} is too long", self.tag()));
        }
        Ok(Header { tag: self.tag(), len })
    }

    fn twice(&self) -> usize {
        self.value_len() * 2
    }
}

// Has the trait and no tag: `header` is not one of its methods.
struct Loose(usize);

impl EncodeValue for Loose {
    fn value_len(&self) -> usize {
        self.0
    }
}

struct Whole {
    bytes: Vec<u8>,
}

impl EncodeValue for Whole {
    fn value_len(&self) -> usize {
        self.bytes.len()
    }
}

impl Sequence for Whole {}

struct Pair<P, K> {
    first: P,
    second: K,
}

impl<P: EncodeValue, K: EncodeValue> EncodeValue for Pair<P, K> {
    fn value_len(&self) -> usize {
        self.first.value_len() + self.second.value_len()
    }
}

impl<P, K> Sequence for Pair<P, K> {}

// A wrapper that has the trait for whatever has it, and the tag only where that has one.
struct Ref<'a, T>(&'a T);

impl<'a, T: EncodeValue> EncodeValue for Ref<'a, T> {
    fn value_len(&self) -> usize {
        self.0.value_len()
    }
}

fn total<T: EncodeValue + Tagged>(of: &T) -> Result<usize, String> {
    let header = of.header()?;
    Ok(header.len + header.tag.0 as usize)
}

fn main() {
    let whole = Whole { bytes: vec![1, 2, 3] };
    println!("{:?} {}", whole.header(), whole.twice());
    println!("{} {}", Loose(4).twice(), Ref(&Loose(5)).twice());
    println!("{:?}", total(&whole));
    let pair = Pair { first: whole, second: Loose(4) };
    println!("{:?} {:?}", pair.header(), total(&pair));
    let long = Pair { first: Loose(7), second: pair };
    println!("{:?} {:?} {}", long.header(), total(&long), long.twice());
}
