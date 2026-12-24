// A thread-local struct of cells of every kind, as a recorder keeps one per thread: scalars, an
// `Option`, a tuple, a struct, arrays of them and a struct of cells inside it.

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

#[derive(Clone, Copy, Default)]
struct Burst {
    calls: u32,
    ns: u64,
}

struct Open {
    mark: Cell<(u64, u64)>,
    parts: [Cell<(u16, u64)>; 3],
    used: Cell<usize>,
}

impl Open {
    const fn new() -> Open {
        Open { mark: Cell::new((0, 0)), parts: [const { Cell::new((0, 0)) }; 3], used: Cell::new(0) }
    }

    fn push(&self, id: u16, ns: u64) {
        let n = self.used.get();
        if n < 3 {
            self.parts[n].set((id, ns));
            self.used.set(n + 1);
        }
    }
}

struct Local {
    tid: Cell<u16>,
    ring: Cell<Option<u32>>,
    busy: Cell<bool>,
    last: Cell<Option<u64>>,
    bursts: [Cell<Burst>; 4],
    hook: Open,
}

static MADE: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static LOCAL: Local = {
        let n = MADE.fetch_add(1, Ordering::SeqCst);
        Local {
            tid: Cell::new(n as u16),
            ring: Cell::new(None),
            busy: Cell::new(false),
            last: Cell::new(None),
            bursts: [const { Cell::new(Burst { calls: 0, ns: 0 }) }; 4],
            hook: Open::new(),
        }
    };
}

fn register(l: &Local) -> u32 {
    let id = 100 + l.tid.get() as u32;
    l.ring.set(Some(id));
    id
}

fn record(slot: usize, ns: u64) -> u32 {
    LOCAL
        .try_with(|l| {
            if l.busy.replace(true) {
                return 0;
            }
            let ring = match l.ring.get() {
                Some(r) => r,
                None => register(l),
            };
            let before = l.last.take();
            l.last.set(Some(before.unwrap_or(0) + ns));
            let mut b = l.bursts[slot].get();
            b.calls += 1;
            b.ns += ns;
            l.bursts[slot].set(b);
            l.hook.push(slot as u16, ns);
            // Entered again while busy: nothing is recorded.
            let again = if ns > 5 { record(slot, 1) } else { 0 };
            l.busy.set(false);
            ring + again
        })
        .unwrap_or(9)
}

fn last(l: &Local) -> Option<u64> {
    l.last.take()
}

fn told() -> String {
    LOCAL.with(|l| {
        let mut out = format!("tid {} ring {:?} used {}", l.tid.get(), l.ring.get(), l.hook.used.get());
        for b in &l.bursts {
            let b = b.get();
            out += &format!(" {}:{}", b.calls, b.ns);
        }
        for p in l.hook.parts.iter().take(l.hook.used.get()) {
            out += &format!(" {:?}", p.get());
        }
        let (a, b) = l.hook.mark.replace((1, 2));
        out += &format!(" mark {a} {b} {:?}", l.hook.mark.get());
        out
    })
}

fn main() {
    println!("made {}", MADE.load(Ordering::SeqCst));
    println!("{}", record(0, 3));
    println!("{}", record(1, 7));
    println!("{}", record(1, 2));
    println!("{}", told());
    let other = thread::spawn(|| format!("{} {} {}", record(2, 4), record(0, 9), told()));
    println!("{}", other.join().unwrap());
    println!("{}", record(3, 1));
    println!("{}", told());
    println!("{:?}", LOCAL.try_with(last));
    println!("{:?}", LOCAL.with(last));
    let from = LOCAL.try_with(|l| {
        l.last.set(Some(4));
        l.last.take()
    });
    println!("{:?}", from.ok().flatten());
    println!("made {}", MADE.load(Ordering::SeqCst));
}
