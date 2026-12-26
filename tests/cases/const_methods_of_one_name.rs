// Blocks for two numbers of one struct, each with a method of one name over a const parameter: moxcms' weights.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Weight<T> {
    x: i32,
    w: T,
}

impl Weight<f32> {
    fn ranged<const GRID: usize>() -> [Weight<f32>; 4] {
        let mut all = [Weight::<f32>::default(); 4];
        for (i, one) in all.iter_mut().enumerate() {
            *one = Weight { x: (i * (GRID - 1)) as i32, w: i as f32 / GRID as f32 };
        }
        all
    }
}

impl Weight<i16> {
    fn ranged<const GRID: usize>() -> [Weight<i16>; 4] {
        let mut all = [Weight::<i16>::default(); 4];
        for (i, one) in all.iter_mut().enumerate() {
            *one = Weight { x: (i * GRID) as i32, w: (i * 100 / GRID) as i16 };
        }
        all
    }
}

fn main() {
    println!("{:?}", Weight::<f32>::ranged::<17>());
    println!("{:?}", Weight::<f32>::ranged::<33>());
    println!("{:?}", Weight::<i16>::ranged::<17>()[3]);
    println!("{:?}", Weight::<i16>::ranged::<33>()[2]);
}
