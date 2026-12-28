//! As number_read_as_another_in_a_stage, where another stage changes a shared cell, so that the trait's method is
//! written as a function of its own, as moxcms' `InPlaceStage::transform`.
use std::cell::RefCell;
use std::rc::Rc;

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
    values: Box<[T; 4]>,
    depth: usize,
}

impl<T: Clone + Reads<f32>> Stage for Table<T> {
    fn run(&self, on: &mut [f32]) -> Result<(), String> {
        if self.depth == 0 {
            return Err("no depth".to_string());
        }
        let scale = 1.0 / ((1u32 << self.depth) - 1) as f32;
        for x in on.iter_mut() {
            *x = self.values[(*x as usize).min(3)].read() * scale;
        }
        Ok(())
    }
}

struct Counted {
    runs: Rc<RefCell<Vec<usize>>>,
}

impl Stage for Counted {
    fn run(&self, on: &mut [f32]) -> Result<(), String> {
        self.runs.borrow_mut().push(on.len());
        on.reverse();
        Ok(())
    }
}

fn prepare<T: Copy + Default + Reads<f32>, const DEPTH: usize>(values: [T; 4], on: &mut [f32]) -> Result<(), String> {
    let table = Table::<T> { values: Box::new(values), depth: DEPTH };
    table.run(on)?;
    Ok(())
}

fn main() {
    let runs = Rc::new(RefCell::new(vec![]));
    let mut on = [0.0, 1.0, 2.0, 9.0];
    println!("{:?} {:?}", prepare::<u8, 8>([255, 51, 0, 102], &mut on), on);
    let stages: Vec<Box<dyn Stage>> = vec![Box::new(Counted { runs: runs.clone() }), Box::new(Counted { runs: runs.clone() })];
    for s in &stages {
        println!("{:?} {:?}", s.run(&mut on), on);
    }
    let mut on = [0.0, 1.0, 2.0];
    println!("{:?} {:?}", prepare::<u16, 16>([65535, 13107, 0, 1], &mut on), on);
    println!("{:?}", Counted { runs: runs.clone() }.run(&mut on));
    let mut on = [0.0, 1.0, 2.0];
    println!("{:?} {:?}", prepare::<f32, 1>([0.5, 0.25, 0.0, 1.0], &mut on), on);
    println!("{:?} {:?}", prepare::<u8, 0>([1, 2, 3, 4], &mut on), runs.borrow());
}
