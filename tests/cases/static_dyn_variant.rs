trait Speak: Send + Sync {
    fn speak(&self, n: u32) -> u32;
}

struct Quiet;

impl Speak for Quiet {
    fn speak(&self, n: u32) -> u32 {
        n
    }
}

struct Loud(Vec<u32>);

impl Speak for Loud {
    fn speak(&self, n: u32) -> u32 {
        n + self.0.iter().sum::<u32>()
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0.len());
    }
}

static QUIET: Quiet = Quiet;

enum Kind {
    Global(&'static dyn Speak),
    Scoped(Box<dyn Speak>),
}

impl Kind {
    fn say(&self, n: u32) -> u32 {
        match self {
            Kind::Global(s) => s.speak(n),
            Kind::Scoped(s) => s.speak(n),
        }
    }
}

fn pick(global: bool) -> Kind {
    if global {
        Kind::Global(&QUIET)
    } else {
        Kind::Scoped(Box::new(Loud(vec![1, 2])))
    }
}

fn main() {
    for global in [true, false, true] {
        let kind = pick(global);
        println!("{}", kind.say(5));
    }
}
