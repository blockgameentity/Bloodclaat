//! `From` of a type of the program for types of `std`: numbers and arrays.
#[derive(Clone, Copy)]
enum Status {
    Ok,
    Busy,
}

impl From<Status> for u8 {
    fn from(s: Status) -> u8 {
        match s {
            Status::Ok => 0,
            Status::Busy => 2,
        }
    }
}

impl From<Status> for u32 {
    fn from(s: Status) -> u32 {
        u32::from(u8::from(s)) + 100
    }
}

struct Error {
    code: u8,
}

impl From<&Error> for [u8; 4] {
    fn from(e: &Error) -> Self {
        [e.code, 1, 2, 3]
    }
}

impl From<Error> for [u8; 4] {
    fn from(e: Error) -> Self {
        Self::from(&e)
    }
}

fn main() {
    let a: u8 = Status::Busy.into();
    let b = u32::from(Status::Ok);
    let bytes: [u8; 4] = Error { code: 9 }.into();
    println!("{a} {b} {:?}", bytes);
}
