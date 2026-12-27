// A stage over numbers that are read as `f32`, where the number's type has impls of the same
// trait for other numbers too: each type reaches its own.
trait Reads<T: 'static + Copy>: 'static + Copy {
    fn read(self) -> T;
}

macro_rules! reads {
    ($($t:ty => $($u:ty),*;)*) => { $($(impl Reads<$u> for $t { fn read(self) -> $u { self as $u } })*)* };
}

reads! {
    u8 => u32, f32, usize;
    u16 => f32, u32, usize;
    f32 => f32, u32, usize;
}

trait Stage {
    fn run(&self, on: &mut [f32]) -> Result<(), String>;
}

struct Table<T> {
    values: Vec<T>,
    depth: usize,
}

impl<T: Clone + Reads<f32>> Stage for Table<T> {
    fn run(&self, on: &mut [f32]) -> Result<(), String> {
        if self.values.is_empty() {
            return Err("no values".to_string());
        }
        let scale = 1.0 / ((1u32 << self.depth) - 1) as f32;
        for x in on.iter_mut() {
            *x = self.values[(*x as usize).min(self.values.len() - 1)].read() * scale;
        }
        Ok(())
    }
}

fn index<T: Reads<usize>>(x: T) -> usize {
    x.read() + 1
}

fn prepare<T: Copy + Default + Reads<f32> + Reads<usize>, const DEPTH: usize>(values: &[T], on: &mut [f32]) -> Result<usize, String>
where
    u32: Reads2<T>,
{
    let mut kept = values.to_vec();
    kept.push(7u32.back());
    let table = Table::<T> { values: kept, depth: DEPTH };
    table.run(on)?;
    Ok(index(values[0]))
}

trait Reads2<T> {
    fn back(self) -> T;
}

impl Reads2<u8> for u32 {
    fn back(self) -> u8 {
        self as u8
    }
}

impl Reads2<u16> for u32 {
    fn back(self) -> u16 {
        self as u16
    }
}

impl Reads2<f32> for u32 {
    fn back(self) -> f32 {
        self as f32
    }
}

fn main() {
    let mut on = [0.0, 1.0, 2.0, 9.0];
    println!("{:?} {:?}", prepare::<u8, 8>(&[255, 51], &mut on), on);
    let mut on = [0.0, 1.0, 2.0];
    println!("{:?} {:?}", prepare::<u16, 16>(&[65535, 13107], &mut on), on);
    let mut on = [0.0, 1.0, 2.0];
    println!("{:?} {:?}", prepare::<f32, 1>(&[0.5, 0.25], &mut on), on);
    println!("{:?}", Table::<u8> { values: vec![], depth: 1 }.run(&mut on));
}
