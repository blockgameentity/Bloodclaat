// The address of a value that a pattern binds: a part of a tuple, and what an arm takes out of an enum.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
#[derive(Default)]
struct Time { sec: i32, min: i32, hour: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct Port { x: f32, width: f32 }

enum Op { Scissor(Rect), Ports(Vec<Port>), Words { start: u32, words: Vec<u32> }, Stop }

fn split() -> (i64, u16) { (3_725, 42) }
fn broken_down(out: *mut Time, seconds: *const i64) -> i32 {
    if out.is_null() || seconds.is_null() { return 22; }
    let s = unsafe { *seconds };
    unsafe { *out = Time { sec: (s % 60) as i32, min: (s / 60 % 60) as i32, hour: (s / 3600) as i32 }; }
    0
}
extern "C" fn scissors(count: u32, rects: *const Rect) -> i32 {
    let mut n = 0;
    for i in 0..count as usize { let r = unsafe { *rects.add(i) }; n += (r.right - r.left) * (r.bottom - r.top); }
    n
}
extern "C" fn ports(count: u32, ports: *const Port) -> f32 { (0..count as usize).map(|i| unsafe { (*ports.add(i)).x + (*ports.add(i)).width }).sum() }
extern "C" fn words(start: u32, count: u32, words: *const u32) -> u32 { start + (0..count as usize).map(|i| unsafe { *words.add(i) }).sum::<u32>() }

impl Op {
    fn run(self) {
        match self {
            Op::Scissor(r) => println!("{}", scissors(1, &r)),
            Op::Ports(p) => println!("{}", ports(p.len() as u32, p.as_ptr())),
            Op::Words { start, words: w } => println!("{}", words(start, w.len() as u32, w.as_ptr())),
            Op::Stop => println!("stop"),
        }
    }
}

fn main() {
    let (seconds, millis) = split();
    let mut local = Time::default();
    let e = broken_down(&mut local, &seconds);
    println!("{e} {}:{}:{} {millis} {seconds}", local.hour, local.min, local.sec);
    let (mut count, step) = (5u32, 2u32);
    let at = &raw mut count;
    unsafe { *at += step; }
    println!("{count}");
    let r = Rect { left: 1, top: 2, right: 5, bottom: 8 };
    for op in [Op::Scissor(r), Op::Ports(vec![Port { x: 1.5, width: 2.0 }, Port { x: 0.5, width: 1.0 }]), Op::Words { start: 7, words: vec![1, 2, 3] }, Op::Stop] { op.run(); }
}
