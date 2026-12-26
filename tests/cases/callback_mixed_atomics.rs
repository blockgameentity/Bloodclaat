//@ gap: a shared atomic borrowed or moved
// A trait that answers a reference to an atomic, for structs at their C address and for one that has none.
use std::sync::atomic::{AtomicU32, Ordering};

#[repr(C)]
pub struct Object { functions: *const *const (), refs: AtomicU32 }
unsafe impl Sync for Object {}
#[repr(transparent)]
struct Table([*const (); 3]);
unsafe impl Sync for Table {}
type This = *const Object;
type One = extern "win64" fn(This) -> u32;

struct Told(&'static str);
impl Drop for Told { fn drop(&mut self) { println!("{} ends", self.0) } }
#[repr(C)]
struct Song { object: Object, told: Vec<Told>, length: u32 }
#[repr(C)]
struct Clock { functions: *const *const (), refs: AtomicU32, ticks: u64, name: String }

trait Kind { const NAME: &'static str; fn weight() -> u32; fn refs(&self) -> &AtomicU32; fn size(&self) -> u64 { 1 } }
impl Kind for Song { const NAME: &'static str = "song"; fn weight() -> u32 { 3 } fn refs(&self) -> &AtomicU32 { &self.object.refs } fn size(&self) -> u64 { self.length as u64 } }
struct Loose { refs: AtomicU32 }
impl Kind for Loose { const NAME: &'static str = "loose"; fn weight() -> u32 { 1 } fn refs(&self) -> &AtomicU32 { &self.refs } }
impl Kind for Clock { const NAME: &'static str = "clock"; fn weight() -> u32 { 40 } fn refs(&self) -> &AtomicU32 { &self.refs } }

// Methods that a struct without an address has too, one of them left to the trait.
struct Rest { beats: u64 }
trait Long { fn long(&self) -> u64; fn label(&self) -> String { format!("{} long", self.long() + self.more(1)) } fn more(&self, by: u64) -> u64 { by } }
impl Long for Song { fn long(&self) -> u64 { self.length as u64 * 2 } }
impl Long for Clock { fn long(&self) -> u64 { self.ticks } fn more(&self, by: u64) -> u64 { self.ticks * by } }
impl Long for Rest { fn long(&self) -> u64 { self.beats } }
extern "win64" fn length<T: Long>(this: This) -> u32 { println!("{}", unsafe { &*this.cast::<T>() }.label()); 0 }

extern "win64" fn add_ref(this: This) -> u32 { unsafe { &*this }.refs.fetch_add(1, Ordering::Relaxed) + 1 }
extern "win64" fn release<T: Kind>(this: This) -> u32 {
    let left = unsafe { (*this.cast::<T>()).refs() }.fetch_sub(1, Ordering::AcqRel) - 1;
    if left == 0 {
        println!("last of a {} {}", T::NAME, unsafe { &*this.cast::<T>() }.size());
        drop(unsafe { Box::from_raw(this.cast_mut().cast::<T>()) });
    }
    left
}
extern "win64" fn weigh<A: Kind, B: Kind>(_this: This) -> u32 { A::weight() * 100 + B::weight() }

static SONG: Table = Table([add_ref as *const (), release::<Song> as *const (), weigh::<Song, Clock> as *const ()]);
static CLOCK: Table = Table([add_ref as *const (), release::<Clock> as *const (), weigh::<Clock, Song> as *const ()]);

fn slot(object: This, at: usize) -> One { unsafe { std::mem::transmute::<*const (), One>(*(*object).functions.add(at)) } }

fn main() {
    println!("{}", Loose { refs: AtomicU32::new(3) }.refs().load(Ordering::Relaxed));
    let song: This = Box::into_raw(Box::new(Song { object: Object { functions: SONG.0.as_ptr(), refs: AtomicU32::new(1) }, told: vec![Told("a"), Told("b")], length: 9 })).cast();
    let clock: This = Box::into_raw(Box::new(Clock { functions: CLOCK.0.as_ptr(), refs: AtomicU32::new(1), ticks: 5, name: "wall".to_string() })).cast();
    println!("{} {}", slot(song, 2)(song), slot(clock, 2)(clock));
    println!("{} {}", unsafe { (*song.cast::<Song>()).length }, unsafe { (*clock.cast::<Clock>()).ticks });
    println!("{}", unsafe { &*clock.cast::<Clock>() }.name);
    println!("{} {} {}", slot(song, 0)(song), slot(song, 1)(song), slot(song, 1)(song));
    let long: [One; 2] = [length::<Song>, length::<Clock>];
    println!("{} {}", long[0](song), long[1](clock));
    println!("{}", Rest { beats: 4 }.label());
    let end: One = release::<Clock>;
    println!("{}", end(clock));
    println!("{}", weigh::<Clock, Clock>(std::ptr::null()));
}
static LOOSE: AtomicU32 = AtomicU32::new(7);

