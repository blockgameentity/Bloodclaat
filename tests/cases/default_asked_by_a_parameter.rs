// A `Default` that has effects, asked for through a type parameter, beside one that has none.
use std::cell::Cell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

static MADE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
struct Numbered {
    n: u64,
}
impl Default for Numbered {
    fn default() -> Self {
        println!("made");
        Numbered {
            n: MADE.fetch_add(1, Ordering::Relaxed),
        }
    }
}
#[derive(Default, Debug)]
struct Pair {
    first: Numbered,
    second: Numbered,
}
#[derive(Default)]
struct Shared {
    seen: Mutex<Vec<u64>>,
}
#[derive(Default, Debug, PartialEq)]
struct Plain {
    x: i32,
}

fn made<T: Default>(have: Option<T>) -> T {
    have.unwrap_or_default()
}
fn twice<T>() -> (T, T)
where
    T: Default,
{
    (T::default(), made(None))
}
struct Slot<T> {
    held: Option<T>,
    turns: Cell<u32>,
}
impl<T: Default> Slot<T> {
    fn new() -> Self {
        Slot {
            held: None,
            turns: Cell::new(0),
        }
    }
    fn get(&mut self) -> &mut T {
        self.turns.set(self.turns.get() + 1);
        self.held.get_or_insert_with(T::default)
    }
    fn renew(&mut self) -> T {
        std::mem::take(self.get())
    }
}

fn main() {
    println!(
        "{:?} {:?}",
        made::<Numbered>(None),
        made(Some(Numbered { n: 40 }))
    );
    println!("{:?} {:?}", twice::<Pair>(), twice::<Plain>());
    let shared: Shared = made(None);
    shared.seen.lock().unwrap().push(5);
    println!("{:?}", shared.seen.lock().unwrap());
    let mut slot: Slot<Numbered> = Slot::new();
    slot.get().n += 100;
    let old = slot.renew();
    println!("{old:?} {:?} {}", slot.held, slot.turns.get());
    let mut plain: Slot<Plain> = Slot::new();
    plain.get().x = 3;
    let old = plain.renew();
    println!("{old:?} {:?}", plain.held);
}
