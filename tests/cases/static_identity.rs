// A static whose reference is kept: every holder of it reaches the same atomics.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct Site {
    name: &'static str,
    hits: AtomicUsize,
    seen: AtomicBool,
}

impl Site {
    const fn new(name: &'static str, start: usize) -> Site {
        Site { name, hits: AtomicUsize::new(start), seen: AtomicBool::new(false) }
    }

    fn hit(&self) -> usize {
        self.seen.store(true, Ordering::Relaxed);
        self.hits.fetch_add(1, Ordering::Relaxed)
    }
}

static FIRST: Site = Site::new("first", 10);
static SECOND: Site = Site::new("second", 20);

trait Seen: Sync {
    fn name(&self) -> &str;
    fn touch(&self) -> usize;
}

impl Seen for Site {
    fn name(&self) -> &str {
        self.name
    }

    fn touch(&self) -> usize {
        self.hit()
    }
}

struct Meta {
    target: &'static str,
    by: &'static dyn Seen,
}

static BOTH: [Site; 2] = [Site::new("left", 1), Site::new("right", 2)];
static META: Meta = Meta { target: "meta", by: &SECOND };

struct Handle {
    site: &'static Site,
}

fn pick(first: bool) -> &'static Site {
    if first { &FIRST } else { &SECOND }
}

pub fn run() -> String {
    let mut out = String::new();
    let kept = Handle { site: &FIRST };
    let all: Vec<Handle> = vec![Handle { site: pick(true) }, Handle { site: pick(false) }];
    out += &format!("{}\n", FIRST.seen.load(Ordering::Relaxed));
    out += &format!("{} {}\n", kept.site.hit(), FIRST.hit());
    for h in &all {
        out += &format!("{} {}\n", h.site.name, h.site.hit());
    }
    let later = pick(false);
    later.hits.store(100, Ordering::Relaxed);
    out += &format!("{} {}\n", SECOND.hits.load(Ordering::Relaxed), all[1].site.hit());
    out += &format!("{} {}\n", FIRST.hits.load(Ordering::Relaxed), kept.site.seen.load(Ordering::Relaxed));
    out += &format!("{} {} {}\n", META.target, META.by.name(), META.by.touch());
    let by: &'static dyn Seen = &SECOND;
    out += &format!("{} {}\n", by.touch(), SECOND.hits.load(Ordering::Relaxed));
    out += &format!("{} {} {}\n", BOTH[1].hit(), BOTH[1].hit(), BOTH[0].hits.load(Ordering::Relaxed));
    out
}
