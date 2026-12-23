//! Supertraits, defaults, recursion and `Drop` behind `dyn`.
fn log(s: &str) {
    println!("{s}");
}

trait Named {
    fn id(&self) -> u32;
}

trait Task: Named {
    fn step(&mut self) -> u32;
    fn total(&self) -> u32 {
        self.id() * 100
    }
}

struct Count {
    n: u32,
}

struct Group {
    n: u32,
    inner: Vec<Box<dyn Task>>,
}

impl Drop for Count {
    fn drop(&mut self) {
        log(&format!("count {}", self.n));
    }
}

impl Named for Count {
    fn id(&self) -> u32 {
        self.n
    }
}

impl Task for Count {
    fn step(&mut self) -> u32 {
        self.n += 1;
        self.n
    }
}

impl Named for Group {
    fn id(&self) -> u32 {
        self.n
    }
}

impl Task for Group {
    fn step(&mut self) -> u32 {
        let mut sum = 0;
        for t in self.inner.iter_mut() {
            sum += t.step();
        }
        sum
    }
    fn total(&self) -> u32 {
        let mut sum = 7;
        for t in &self.inner {
            sum += t.total();
        }
        sum
    }
}

fn make() -> Box<dyn Task> {
    let mut inner: Vec<Box<dyn Task>> = Vec::new();
    inner.push(Box::new(Count { n: 1 }));
    inner.push(Box::new(Count { n: 2 }));
    Box::new(Group { n: 9, inner })
}

fn work() -> u32 {
    let mut a = make();
    let s = a.step();
    let t = a.total();
    log(&format!("{s} {t} {}", a.id()));
    let mut b: Box<dyn Task> = Box::new(Count { n: 7 });
    log("replace");
    b = Box::new(Count { n: 8 });
    log("replaced");
    b.step()
}

pub fn run() -> String {
    let r = work();
    format!("{r}\n")
}
