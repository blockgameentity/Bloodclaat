//@ gap: Slots.wake_first: write through a `&mut` held in a struct or answered by a call
//! Not translated: a `&mut` out of what `next` of the program's own iterator answers, written through, as the mutex of
//! futures-util wakes the first of `waiters.iter_mut().next()`: the waiter would be woken in a copy.
pub enum Waiter {
    Waiting(u32),
    Woken,
}

impl Waiter {
    fn wake(&mut self) {
        *self = Waiter::Woken;
    }
}

pub struct Slots {
    list: Vec<Waiter>,
}

pub struct SlotsMut<'a> {
    of: &'a mut Slots,
    at: usize,
}

impl<'a> SlotsMut<'a> {
    fn left(&self) -> usize {
        self.of.list.len() - self.at
    }
}

impl<'a> Iterator for SlotsMut<'a> {
    type Item = (usize, &'a mut Waiter);
    fn next(&mut self) -> Option<Self::Item> {
        self.at += 1;
        let at = self.at - 1;
        let one: *mut Waiter = self.of.list.get_mut(at)?;
        Some((at, unsafe { &mut *one }))
    }
}

impl Slots {
    fn iter_mut(&mut self) -> SlotsMut<'_> {
        SlotsMut { of: self, at: 0 }
    }

    fn wake_first(&mut self) {
        if let Some((_, waiter)) = self.iter_mut().next() {
            waiter.wake();
        }
    }
}

fn main() {
    let mut slots = Slots { list: vec![Waiter::Waiting(4), Waiter::Woken] };
    println!("{}", slots.iter_mut().left());
    slots.wake_first();
    for one in &slots.list {
        println!("{}", if let Waiter::Waiting(n) = one { *n } else { 0 });
    }
}
