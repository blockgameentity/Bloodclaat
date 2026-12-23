use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicU8, Ordering};

trait Value {
    fn record(&self) -> String;
}

struct DisplayValue<T: fmt::Display>(T);

impl<T: fmt::Display> Value for DisplayValue<T> {
    fn record(&self) -> String {
        format!("{}", self.0)
    }
}

impl Value for u64 {
    fn record(&self) -> String {
        format!("u64:{}", self)
    }
}

trait Callsite: Sync {
    fn metadata(&self) -> &Metadata;
}

struct Identifier(&'static dyn Callsite);

struct Metadata {
    name: &'static str,
    names: &'static [&'static str],
    id: Identifier,
}

struct DefaultCallsite {
    interest: AtomicU8,
    meta: &'static Metadata,
    next: AtomicPtr<DefaultCallsite>,
}

impl DefaultCallsite {
    const fn new(meta: &'static Metadata) -> DefaultCallsite {
        DefaultCallsite { interest: AtomicU8::new(0), meta, next: AtomicPtr::new(std::ptr::null_mut()) }
    }

    fn interest(&'static self) -> u8 {
        if self.interest.load(Ordering::Relaxed) == 0 {
            println!("register {}", self.meta.name);
            self.interest.store(2, Ordering::Relaxed);
        }
        self.interest.fetch_add(1, Ordering::Relaxed)
    }
}

impl Callsite for DefaultCallsite {
    fn metadata(&self) -> &Metadata {
        self.meta
    }
}

struct FieldName<const N: usize>([u8; N]);

impl<const N: usize> FieldName<N> {
    const fn new(input: &str) -> Self {
        let input = input.as_bytes();
        let mut out = [0u8; N];
        let mut i = 0;
        while i < N {
            out[i] = input[i];
            i += 1;
        }
        FieldName(out)
    }

    const fn as_str(&self) -> &str {
        match std::str::from_utf8(&self.0) {
            Ok(s) => s,
            Err(_) => "",
        }
    }
}

fn warn(why: &str, n: u64) {
    static CALLSITE: DefaultCallsite = {
        static META: Metadata = Metadata {
            name: "event audio",
            names: &[{
                const NAME: FieldName<3> = FieldName::new("why");
                NAME.as_str()
            }],
            id: Identifier(&CALLSITE),
        };
        DefaultCallsite::new(&META)
    };
    let interest = CALLSITE.interest();
    if interest != 0 {
        let meta = CALLSITE.metadata();
        let values: &[&dyn Value] = &[&DisplayValue(why), &n];
        for v in values {
            println!("{}: {} {} {}", meta.name, meta.names[0], v.record(), interest);
        }
        println!("{}", meta.id.0.metadata().name);
    }
}

/// A static in a generic function is one for every copy of it.
fn missing<const SLOT: usize>() -> u64 {
    static SITE: DefaultCallsite = {
        static META: Metadata = Metadata { name: "slot", names: &["slot"], id: Identifier(&SITE) };
        DefaultCallsite::new(&META)
    };
    const BASE: u64 = 8;
    SITE.interest() as u64 * 100 + SLOT as u64 * BASE
}

/// A flag for each copy, in an array of arrays.
fn once<const KIND: usize, const SLOT: usize>() -> bool {
    static REPORTED: [[AtomicBool; 3]; 2] = [const { [const { AtomicBool::new(false) }; 3] }; 2];
    static HITS: AtomicU64 = AtomicU64::new(0);
    println!("hits {}", HITS.fetch_add(1, Ordering::Relaxed));
    !REPORTED[KIND][SLOT].swap(true, Ordering::Relaxed)
}

fn main() {
    warn("gone", 1);
    warn("still gone", 2);
    warn("last", 4);
    println!("{} {} {}", missing::<1>(), missing::<2>(), missing::<1>());
    println!("{} {} {} {}", once::<0, 2>(), once::<1, 0>(), once::<0, 2>(), once::<1, 0>());
    println!("{}", once::<1, 2>());
}
