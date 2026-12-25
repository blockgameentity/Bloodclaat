use std::marker::PhantomData;

trait Cardinality {
    const MIN: usize;
}

struct MaybeEmpty;
impl Cardinality for MaybeEmpty {
    const MIN: usize = 0;
}

struct NonEmpty;
impl Cardinality for NonEmpty {
    const MIN: usize = 1;
}

struct Reader {
    left: Vec<u8>,
}

trait Codec: Sized {
    fn read(input: &mut Reader) -> Result<Self, String>;
}

struct Payload<C: Cardinality = MaybeEmpty>(Vec<u8>, PhantomData<C>);

impl<C: Cardinality> Codec for Payload<C> {
    fn read(input: &mut Reader) -> Result<Self, String> {
        if input.left.len() < C::MIN {
            return Err(format!("needs {}", C::MIN));
        }
        Ok(Payload(std::mem::take(&mut input.left), PhantomData))
    }
}

// An impl that does input and output, so that `read` cannot stay in the trait.
struct Loud;

impl Codec for Loud {
    fn read(input: &mut Reader) -> Result<Self, String> {
        println!("reading {} bytes", input.left.len());
        Ok(Loud)
    }
}

struct Name(Vec<u8>);

impl Codec for Name {
    fn read(input: &mut Reader) -> Result<Self, String> {
        Ok(Name(Payload::<NonEmpty>::read(input)?.0))
    }
}

fn run(first: &mut Reader, second: &mut Reader, third: &mut Reader) {
    match Name::read(first) {
        Ok(n) => println!("{:?}", n.0),
        Err(e) => println!("{e}"),
    }
    match Payload::<MaybeEmpty>::read(second) {
        Ok(p) => println!("{:?}", p.0),
        Err(e) => println!("{e}"),
    }
    let _ = Loud::read(third);
}

fn main() {
    for text in ["ab", ""] {
        let mut first = Reader { left: text.as_bytes().to_vec() };
        let mut second = Reader { left: text.as_bytes().to_vec() };
        let mut third = Reader { left: text.as_bytes().to_vec() };
        run(&mut first, &mut second, &mut third);
    }
}
