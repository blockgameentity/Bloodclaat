//! A function that is written where it is called, with a closure's body in it, where a local of the function goes by the name of one
//! that the closure captures: as read_byte(in_iter, flags, |b| byte = b) of miniz_oxide, whose own arm binds a `byte`.
pub struct Input<'a> {
    left: &'a [u8],
}

fn read_byte(input: &mut Input, short: i32, f: impl FnOnce(u8) -> i32) -> i32 {
    match input.left.split_first() {
        Some((&byte, rest)) => {
            input.left = rest;
            f(byte)
        }
        None => short,
    }
}

fn read_input<T>(input: &mut Input, f: impl FnOnce(&mut Input) -> T) -> T {
    let byte = input.left.len() as u8;
    let made = f(input);
    input.left = &input.left[(byte as usize - input.left.len()).min(0)..];
    made
}

fn assigns(input: &mut Input) -> (i32, u8) {
    let mut byte = 100;
    let n = read_byte(input, -1, |b| {
        byte = b;
        1
    });
    (n, byte)
}

fn reads(input: &mut Input) -> (i32, u8) {
    let mut last = 0;
    let byte = 100;
    let n = read_byte(input, -1, |b| {
        last = byte + b;
        byte as i32
    });
    (n, last)
}

fn nested(input: &mut Input) -> (i32, u8) {
    let mut byte = 50;
    let n = read_input(input, |i| {
        let short = byte as i32;
        read_byte(i, -7, |b| {
            byte += b;
            short + b as i32
        })
    });
    (n, byte)
}

fn main() {
    let mut input = Input { left: &[1, 2, 3, 4, 5] };
    println!("{:?}", assigns(&mut input));
    println!("{:?}", reads(&mut input));
    println!("{:?}", nested(&mut input));
    println!("{:?} {:?}", assigns(&mut input), assigns(&mut input));
    println!("{:?} {:?}", reads(&mut input), nested(&mut input));
}
