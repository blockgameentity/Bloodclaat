static LOG: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn note(what: &str, x: u32) -> u32 {
    LOG.lock().unwrap().push_str(&format!("{what}{x} "));
    x
}

mod taking {
    pub fn first_over(items: impl Iterator<Item = u32>, limit: u32) -> Option<u32> {
        for x in items {
            crate::note("saw", x);
            if x > limit {
                return Some(x);
            }
        }
        None
    }

    pub fn all<I: Iterator<Item = u32>>(items: I) -> Vec<u32> {
        items.collect()
    }

    pub fn two(mut items: impl Iterator<Item = (usize, u32)>) -> String {
        let a = items.next();
        let b = items.next();
        format!("{a:?} {b:?}")
    }
}

struct Shader {
    stage: u32,
}

impl Shader {
    fn hash(&self) -> u32 {
        note("h", self.stage * 7)
    }
}

pub fn run() -> String {
    let shaders = vec![Shader { stage: 1 }, Shader { stage: 2 }, Shader { stage: 3 }, Shader { stage: 4 }];
    let base = 100u32;
    let mut out = format!("{:?}\n", taking::first_over(shaders.iter().map(|s| s.hash() + base), 110));
    out += &format!("{:?}\n", taking::all(shaders.iter().map(|s| s.hash()).filter(|h| *h > 10)));
    out += &format!("{}\n", taking::two((5u32..9).map(|x| note("r", x)).enumerate()));
    out += &format!("{:?}\n", taking::all(vec![9u32, 8].into_iter()));
    let kept = shaders.iter().map(move |s| s.hash() + base);
    note("between", 0);
    out += &format!("{:?}\n", taking::first_over(kept, 110));
    out += &LOG.lock().unwrap();
    out
}
