struct Wrapped<F>(F);

struct Source<F> {
    file: Wrapped<F>,
}

impl<F> Source<F> {
    fn process<C: FnMut(u32, &mut Wrapped<F>) -> Result<u32, String>>(&mut self, mut callback: C) -> Result<u32, String> {
        callback(1, &mut self.file)
    }
}

struct Ping {
    event: Source<Vec<u32>>,
}

impl Ping {
    fn run(&mut self, callback: &mut impl FnMut(u32)) -> Result<u32, String> {
        self.event.process(|n, held| {
            if held.0.len() > 9 {
                return Err("full".into());
            }
            held.0.push(n);
            callback(n);
            Ok(held.0.len() as u32)
        })
    }
}

fn main() {
    let mut p = Ping { event: Source { file: Wrapped(Vec::new()) } };
    let mut total = 0;
    println!("{:?}", p.run(&mut |n| total += n));
    println!("{:?} {total}", p.run(&mut |n| total += n));
}
