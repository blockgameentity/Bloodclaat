use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

static SEEN: AtomicU64 = AtomicU64::new(0);

struct Reader {
    data: Vec<u8>,
    at: usize,
}

type Decode = fn(&Reader, &mut Vec<u64>);

struct Handler {
    name: &'static str,
    decode: Decode,
}

fn raw(r: &Reader, out: &mut Vec<u64>) {
    let b = r.data[r.at];
    let p = &b as *const u8;
    out.push(unsafe { *p } as u64);
}

fn counted(r: &Reader, out: &mut Vec<u64>) {
    out.push(SEEN.fetch_add(1, Relaxed) + r.data.len() as u64);
}

fn plain(r: &Reader, out: &mut Vec<u64>) {
    out.push(r.at as u64);
}

fn loud(x: u64) -> u64 {
    println!("loud {x}");
    x + 1
}

fn louder(x: u64) -> u64 {
    println!("louder {x}");
    x * 10
}

fn quiet(a: u32, b: u32) -> u32 {
    a * 100 + b
}

fn each(all: &mut Vec<(fn(u64) -> u64, u64)>) {
    for p in all.iter_mut() {
        p.1 = (p.0)(p.1);
    }
}

type Provider = fn(&mut Vec<(String, u64)>);

fn fields(out: &mut Vec<(String, u64)>) {
    println!("fields");
    out.push(("fields".into(), SEEN.load(Relaxed)));
}

fn announce() {
    println!("announced");
}

struct Table {
    handlers: Vec<Handler>,
    pair: (fn(u64) -> u64, fn(u64) -> u64),
    hook: Option<fn()>,
}

fn pick(up: bool) -> fn(u64) -> u64 {
    if up { louder } else { loud }
}

fn run(f: fn(u64) -> u64, n: u64) -> u64 {
    f(n)
}

fn main() {
    let table = Table {
        handlers: vec![
            Handler { name: "raw", decode: raw },
            Handler { name: "counted", decode: counted },
            Handler { name: "plain", decode: plain },
            Handler { name: "again", decode: counted },
        ],
        pair: (loud, louder),
        hook: Some(announce),
    };
    let r = Reader { data: vec![5, 6, 7], at: 2 };
    let mut out = Vec::new();
    for h in &table.handlers {
        (h.decode)(&r, &mut out);
        println!("{} {:?}", h.name, out);
    }
    println!("{} {}", (table.pair.0)(3), (table.pair.1)(4));
    if let Some(hook) = table.hook {
        hook();
    }
    let chosen = pick(true);
    println!("{}", chosen(7));
    println!("{}", run(pick(false), 8));
    println!("{}", run(louder, 9));
    let apply: fn(&mut Vec<(fn(u64) -> u64, u64)>) = each;
    let mut pairs: Vec<(fn(u64) -> u64, u64)> = vec![(loud, 1), (louder, 2)];
    apply(&mut pairs);
    println!("{} {}", pairs[0].1, pairs[1].1);
    let providers: Vec<Provider> = vec![fields, |out| out.push(("closed".into(), SEEN.fetch_add(1, Relaxed))), |out| {
        println!("second");
        out.push(("second".into(), 2));
    }];
    let mut listed = Vec::new();
    for p in &providers {
        p(&mut listed);
    }
    println!("{listed:?}");
    let q: fn(u32, u32) -> u32 = quiet;
    println!("{}", q(1, 2));
}
