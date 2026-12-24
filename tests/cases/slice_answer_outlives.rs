//! What a function takes of a slice it then narrows lasts as long as the bytes do, though their
//! owner is named no more: a freed buffer would show what was allocated after it.
struct Input<'a> {
    rest: &'a [u8],
}

struct Owner {
    bytes: Vec<u8>,
}

impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let head = &self.rest[..n];
        self.rest = &self.rest[n..];
        head
    }
}

fn first<'a>(mut i: Input<'a>) -> &'a [u8] {
    i.rest = &i.rest[1..];
    let head = &i.rest[..3];
    i.rest = &i.rest[3..];
    head
}

fn through<'a>(data: &'a [u8]) -> &'a [u8] {
    let mut i = Input { rest: data };
    i.take(2)
}

fn make(n: u8) -> Vec<u8> {
    (0..40).map(|i| i + n).collect()
}

fn churn() -> u64 {
    let mut sum = 0;
    for n in 0..8 {
        let other = make(100 + n);
        sum += other[0] as u64 + other[39] as u64;
    }
    sum
}

fn method() {
    let v = make(1);
    let mut i = Input { rest: &v };
    let r = i.take(3);
    let sum = churn();
    println!("{:?} {}", r, sum);
}

fn by_value() {
    let v = make(1);
    let r = first(Input { rest: &v });
    let sum = churn();
    println!("{:?} {}", r, sum);
}

fn through_local() {
    let v = make(1);
    let r = through(&v);
    let sum = churn();
    println!("{:?} {}", r, sum);
}

fn of_field() {
    let owner = Owner { bytes: make(1) };
    let r = first(Input { rest: &owner.bytes });
    let sum = churn();
    println!("{:?} {}", r, sum);
}

fn of_field_method() {
    let owner = Owner { bytes: make(1) };
    let mut i = Input { rest: &owner.bytes };
    let r = i.take(3);
    let sum = churn();
    println!("{:?} {}", r, sum);
}

fn main() {
    method();
    by_value();
    through_local();
    of_field();
    of_field_method();
}
