//! A derived `Debug` of a struct that keeps a `&mut` or a `&` of a type parameter, as futures' `FillBuf` and tower's
//! `Ready`.
#[derive(Debug)]
pub struct FillBuf<'a, R: ?Sized> {
    reader: Option<&'a mut R>,
}

#[derive(Debug)]
pub struct Ready<'a, T>(&'a T, u32);

#[derive(Debug)]
pub struct Reader {
    name: String,
}

fn fill<R: ?Sized>(reader: &mut R) -> FillBuf<'_, R> {
    FillBuf { reader: Some(reader) }
}

fn main() {
    let mut reader = Reader { name: "a".to_string() };
    println!("{:?}", Ready(&reader, 3));
    println!("{:?}", fill(&mut reader));
    let empty: FillBuf<'_, Reader> = FillBuf { reader: None };
    println!("{empty:?}");
}
