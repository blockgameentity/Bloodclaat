//! Handles written through `&mut`: nested fields, a method called on a field, a borrow a local
//! keeps, early returns out of one, two handles at once.

struct Reader {
    hold: u64,
    bits: u8,
}

impl Reader {
    fn prime(&mut self, bits: u8, value: u64) {
        self.hold |= value << self.bits;
        self.bits += bits;
    }

    fn pop(&mut self) -> u64 {
        let low = self.hold & 1;
        self.hold >>= 1;
        self.bits -= 1;
        low
    }
}

struct State {
    reader: Reader,
    total: u64,
    steps: u32,
}

fn step(state: &mut State, value: u64) -> bool {
    state.reader.prime(4, value);
    state.steps += 1;
    if value > 9 {
        return false;
    }
    state.total += value;
    true
}

fn peek(state: &State) -> u64 {
    state.total * 100 + state.steps as u64
}

struct Stream {
    state: *mut State,
}

impl Stream {
    fn run(&mut self, value: u64) -> u64 {
        // SAFETY: made by `make` and ended last.
        let state = unsafe { &mut *self.state };
        if !step(state, value) {
            return peek(state);
        }
        state.total += 1;
        unsafe { (*self.state).steps + 1000 * (*self.state).reader.bits as u32 }.into()
    }
}

fn make() -> Stream {
    Stream { state: Box::into_raw(Box::new(State { reader: Reader { hold: 0, bits: 0 }, total: 0, steps: 0 })) }
}

fn reader_is_odd(reader: &mut Reader) -> bool {
    reader.pop() == 1
}

fn checked(state: *mut State, limit: u64) -> Option<u64> {
    // SAFETY: a live box.
    let state = unsafe { &mut *state };
    let total = state.total.checked_sub(limit)?;
    state.total = total;
    Some(state.reader.pop())
}

fn main() {
    let mut a = make();
    let mut b = make();
    println!("{} {}", a.run(3), b.run(12));
    println!("{}", a.run(5));
    unsafe {
        (*a.state).reader.prime(2, 1);
        let first = &mut *a.state;
        let second = &mut *b.state;
        first.total += second.total + 7;
        second.total += first.total;
        let low = (*a.state).reader.pop();
        println!("{low} {} {}", (*a.state).total, (*b.state).total);
    }
    println!("{:?} {:?}", checked(a.state, 1), checked(a.state, 1000));
    unsafe {
        // A borrow of a field, kept, and one of the whole lent only to be read.
        let reader = &mut (*b.state).reader;
        reader.prime(3, 5);
        let total = &mut (*b.state).total;
        *total += 2;
        if reader_is_odd(&mut (*b.state).reader) {
            (*b.state).steps += 10;
        }
        println!("{} {}", peek(&*b.state), (*b.state).reader.hold);
    }
    unsafe {
        println!("{} {} {}", (*a.state).total, (*a.state).reader.hold, (*a.state).reader.bits);
        drop(Box::from_raw(a.state));
        drop(Box::from_raw(b.state));
    }
}
