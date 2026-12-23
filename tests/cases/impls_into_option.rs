//! A parameter bounded by `Into<Option<T>>`: callers give a `T` or an `Option<T>`.
struct Window {
    pixel: Option<u32>,
    border: Option<u8>,
}

impl Window {
    fn pixel<I>(mut self, value: I) -> Self
    where
        I: Into<Option<u32>>,
    {
        self.pixel = value.into();
        self
    }

    fn border(mut self, value: impl Into<Option<u8>>) -> Self {
        self.border = value.into();
        self
    }
}

fn main() {
    let w = Window { pixel: None, border: Some(1) };
    let n = 6u32;
    let w = w.pixel(n + 1).border(None);
    println!("{:?} {:?}", w.pixel, w.border);
    let w = w.pixel(None).border(3);
    println!("{:?} {:?}", w.pixel, w.border);
    let w = w.pixel(Some(9)).border(Some(4));
    println!("{:?} {:?}", w.pixel, w.border);
}
