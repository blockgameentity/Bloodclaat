//@ gap: a `&mut` of the receiver kept in the struct that is answered
struct ByRef<'a, P>(&'a mut P);

trait Step {
    fn step(&mut self) -> u32;
    fn by_ref(&mut self) -> ByRef<'_, Self>
    where
        Self: Sized,
    {
        ByRef(self)
    }
}

struct Count(u32);

impl Step for Count {
    fn step(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

fn main() {
    let mut c = Count(0);
    println!("{}", c.step());
    let b = c.by_ref();
    println!("{}", b.0.step());
}
