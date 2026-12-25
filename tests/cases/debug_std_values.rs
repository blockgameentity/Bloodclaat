// `{:?}` of locks a struct owns, of a slice's `Iter` and of `PhantomData`.
use std::marker::PhantomData;
use std::sync::{Mutex, RwLock};

#[derive(Debug)]
pub struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
pub struct Shared {
    count: Mutex<u32>,
    points: RwLock<Vec<i32>>,
}

#[derive(Debug)]
pub struct Walk<'a> {
    left: std::slice::Iter<'a, u32>,
}

#[derive(Debug)]
pub struct Empty<T, E>(PhantomData<T>, PhantomData<E>);

#[derive(Debug)]
pub struct Once<T, E>(Option<T>, PhantomData<E>);

#[derive(Debug)]
pub struct Tagged<K> {
    at: u32,
    kind: PhantomData<K>,
}

pub fn run() -> String {
    let mut out = String::new();
    let shared = Shared { count: Mutex::new(3), points: RwLock::new(vec![1, 2]) };
    *shared.count.lock().unwrap() += 1;
    out += &format!("{shared:?}\n{shared:#?}\n");
    {
        let held = shared.count.lock().unwrap();
        let read = shared.points.read().unwrap();
        out += &format!("{shared:?} {} {}\n", *held, read.len());
    }
    out += &format!("{:?}\n", shared.count);

    let numbers = [5u32, 6, 7];
    let mut it = numbers.iter();
    out += &format!("{it:?}\n{it:#?}\n");
    it.next();
    let walk = Walk { left: it };
    out += &format!("{walk:?}\n{walk:#?}\n");

    let empty: Empty<Point, Vec<u8>> = Empty(PhantomData, PhantomData);
    out += &format!("{empty:?}\n{empty:#?}\n");
    let once: Once<u8, (Option<i32>, &'static str)> = Once(Some(4), PhantomData);
    out += &format!("{once:?}\n");
    let tagged: Tagged<Tagged<String>> = Tagged { at: 1, kind: PhantomData };
    out += &format!("{tagged:?}\n");
    out += &format!("{:?}\n", PhantomData::<(Option<Point>, [u8; 2], Box<Point>)>);
    out
}
