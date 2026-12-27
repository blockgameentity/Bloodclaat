// A getter that answers what a raw pointer in a struct points at, as `InOut::get_out`.
struct Slot<'a> {
    to: *mut u32,
    seen: u32,
    _of: std::marker::PhantomData<&'a mut u32>,
}

impl<'a> Slot<'a> {
    fn new(of: &'a mut Vec<u32>) -> Slot<'a> {
        Slot { to: of.as_mut_ptr(), seen: 0, _of: std::marker::PhantomData }
    }
    fn get_out(&mut self) -> &mut u32 {
        unsafe { &mut *self.to }
    }
    fn seen(&mut self) -> &mut u32 {
        &mut self.seen
    }
}

fn main() {
    let mut n = vec![4u32, 5];
    let mut slot = Slot::new(&mut n);
    *slot.get_out() = 9;
    *slot.get_out() += 1;
    *slot.seen() += 1;
    let seen = slot.seen;
    println!("{:?} {}", n, seen);
}
