use std::marker::PhantomData;

// The type arguments of a call of a method that the trait gives, where only the answer names them, as
// zerovec's `<MultiFieldsULE<2, Format> as VarULE>::parse_bytes(bytes)?`.
trait Form: Copy {
    const WIDTH: usize;
}

#[derive(Clone, Copy)]
struct Narrow;
#[derive(Clone, Copy)]
struct Wide;

impl Form for Narrow {
    const WIDTH: usize = 1;
}
impl Form for Wide {
    const WIDTH: usize = 2;
}

#[derive(Debug)]
struct Bad(usize);

trait Raw: Sized {
    fn check(bytes: &[u8]) -> Result<(), Bad>;
    fn from_checked(bytes: &[u8]) -> Self;
    fn parse(bytes: &[u8]) -> Result<Self, Bad> {
        Self::check(bytes)?;
        Ok(Self::from_checked(bytes))
    }
}

struct Fields<const N: usize, F: Form> {
    bytes: Vec<u8>,
    form: PhantomData<F>,
}

impl<const N: usize, F: Form> Fields<N, F> {
    fn field(&self, at: usize) -> &[u8] {
        &self.bytes[at * F::WIDTH..(at + 1) * F::WIDTH]
    }
}

impl<const N: usize, F: Form> Raw for Fields<N, F> {
    fn check(bytes: &[u8]) -> Result<(), Bad> {
        if bytes.len() == N * F::WIDTH { Ok(()) } else { Err(Bad(bytes.len())) }
    }
    fn from_checked(bytes: &[u8]) -> Self {
        Fields { bytes: bytes.to_vec(), form: PhantomData }
    }
}

struct Pair<F: Form> {
    fields: Fields<2, F>,
}

impl<F: Form> Raw for Pair<F> {
    fn check(bytes: &[u8]) -> Result<(), Bad> {
        let fields = <Fields<2, F> as Raw>::parse(bytes)?;
        if fields.field(0) == fields.field(1) { Err(Bad(0)) } else { Ok(()) }
    }
    fn from_checked(bytes: &[u8]) -> Self {
        Pair { fields: Fields::from_checked(bytes) }
    }
}

fn show<F: Form>(bytes: &[u8]) {
    match Pair::<F>::parse(bytes) {
        Ok(p) => println!("{:?} {:?}", p.fields.field(0), p.fields.field(1)),
        Err(Bad(n)) => println!("bad {n}"),
    }
}

fn main() {
    show::<Narrow>(&[1, 2]);
    show::<Wide>(&[1, 2, 3, 4]);
    show::<Wide>(&[1, 2]);
    show::<Narrow>(&[7, 7]);
}
