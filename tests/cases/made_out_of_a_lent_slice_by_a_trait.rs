// A trait that lends `Self` out of a list, for reading and for writing, as image's `Pixel::from_slice`.
trait Pixel: Sized {
    fn of(list: &[Self], at: usize) -> &Self;
    fn of_mut(list: &mut [Self], at: usize) -> &mut Self;
    fn sum(&self) -> u32;
}

#[derive(Clone, Debug)]
struct Rgb([u8; 3]);

impl Pixel for Rgb {
    fn of(list: &[Self], at: usize) -> &Self { &list[at] }
    fn of_mut(list: &mut [Self], at: usize) -> &mut Self { &mut list[at] }
    fn sum(&self) -> u32 { self.0.iter().map(|x| *x as u32).sum() }
}

fn first<P: Pixel>(list: &[P]) -> u32 { P::of(list, 0).sum() }
fn sum_mut<P: Pixel>(list: &mut [P]) -> u32 { P::of_mut(list, 1).sum() }

fn main() {
    let mut list = vec![Rgb([1, 2, 3]), Rgb([4, 5, 6])];
    println!("{} {}", first(&list), sum_mut(&mut list));
    println!("{:?}", list);
}
