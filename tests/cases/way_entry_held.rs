//@ gap: a struct that holds a `&mut`
struct Flat {
    values: Vec<u64>,
}

struct Slot<'a> {
    v: &'a mut Flat,
    index: usize,
}

impl Flat {
    fn slot(&mut self, index: usize) -> Slot<'_> {
        Slot { v: self, index }
    }
}

impl<'a> Slot<'a> {
    fn get(self) -> &'a mut u64 {
        &mut self.v.values[self.index]
    }
}

fn main() {
    let mut f = Flat { values: vec![1, 2] };
    let held = f.slot(1);
    let x = held.get();
    *x += 1;
    println!("{:?}", f.values);
}
