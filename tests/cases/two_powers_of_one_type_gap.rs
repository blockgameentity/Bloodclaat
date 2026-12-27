//@ gap: call on a type parameter of a trait method that needs effects
pub trait Pow<R> {
    type Output;
    fn pow(self, by: R) -> Self::Output;
}

impl Pow<f32> for f32 {
    type Output = f32;
    fn pow(self, by: f32) -> f32 {
        self.powf(by)
    }
}

impl Pow<f64> for f64 {
    type Output = f64;
    fn pow(self, by: f64) -> f64 {
        self.powf(by)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb<T> {
    pub r: T,
    pub g: T,
}

impl<T> Pow<T> for Rgb<T>
where
    T: Copy + Pow<T, Output = T>,
{
    type Output = Rgb<T>;
    fn pow(self, by: T) -> Rgb<T> {
        Rgb { r: self.r.pow(by), g: self.g.pow(by) }
    }
}

impl<T> Pow<Rgb<T>> for Rgb<T>
where
    T: Copy + Pow<T, Output = T>,
{
    type Output = Rgb<T>;
    fn pow(self, by: Rgb<T>) -> Rgb<T> {
        Rgb { r: self.r.pow(by.r), g: self.g.pow(by.g) }
    }
}

pub fn run() -> String {
    let a = Rgb { r: 2.0f32, g: 3.0 };
    let b = Rgb { r: 2.0f64, g: 0.5 };
    format!("{:?} {:?} {:?} {:?}", a.pow(2.0), a.pow(Rgb { r: 3.0, g: 1.0 }), b.pow(3.0), b.pow(Rgb { r: 0.5, g: 2.0 }))
}
