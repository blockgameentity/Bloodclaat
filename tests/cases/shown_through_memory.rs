// A `Debug` by hand that reads through a pointer, asked by the derived ones of what holds it, two deep, and by a
// `Display` that shows one of those.
use std::fmt;

#[derive(Clone, Copy)]
struct Id {
    at: *const u8,
    len: usize,
}

impl fmt::Debug for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Id(")?;
        for i in 0..self.len {
            if i > 0 {
                write!(f, ".")?;
            }
            write!(f, "{}", unsafe { *self.at.add(i) })?;
        }
        write!(f, ")")
    }
}

#[derive(Clone, Copy, Debug)]
enum Extended {
    Required(Id),
    IfPresent(Id),
}

#[derive(Clone, Copy, Debug)]
struct Usage {
    inner: Extended,
}

#[derive(Clone, Debug)]
struct Context {
    required: Usage,
    present: Vec<usize>,
}

#[derive(Clone, Debug)]
enum Failure {
    NotFound(Context),
    Other,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

fn main() {
    let bytes = vec![1u8, 3, 6];
    let id = Id { at: bytes.as_ptr(), len: 3 };
    let usage = Usage { inner: Extended::Required(id) };
    println!("{usage:?}");
    println!("{:?}", Usage { inner: Extended::IfPresent(Id { at: bytes.as_ptr(), len: 1 }) });
    let failure = Failure::NotFound(Context { required: usage, present: vec![1, 2] });
    println!("{failure} {}", Failure::Other);
    println!("{failure:#?}");
    println!("{}", bytes.len());
}
