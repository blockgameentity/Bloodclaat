// `if let Some(x) = self.first.as_mut()` whose body ends by putting something else there: what was
// taken out for the borrow must not be put back over it.
#[derive(Debug)]
struct Steps(Vec<u32>);

impl Steps {
    fn step(&mut self) -> Result<u32, String> {
        self.0.pop().ok_or_else(|| "empty".to_string())
    }
}

#[derive(Debug)]
struct Pair<A> {
    first: Option<A>,
    sum: u32,
}

impl Pair<Steps> {
    fn once(&mut self) -> Result<u32, String> {
        if let Some(first) = self.first.as_mut() {
            self.sum += first.step()?;
            self.first = None;
        }
        Ok(self.sum)
    }

    fn matched(&mut self) -> Result<u32, String> {
        match &mut self.first {
            Some(first) => {
                let n = first.step()?;
                if n > 5 {
                    self.first = Some(Steps(vec![n]));
                    return Ok(n);
                }
                self.sum += n;
                first.0.push(1);
            }
            None => self.first = Some(Steps(vec![9, 3])),
        }
        Ok(self.sum)
    }
}

#[derive(Debug)]
enum State {
    Running { steps: Steps, count: u32 },
    Done(u32),
}

fn drive(state: &mut State) -> Result<bool, String> {
    if let State::Running { steps, count } = state {
        let n = steps.step()?;
        *count += n;
        if n == 1 {
            *state = State::Done(*count);
            return Ok(true);
        }
        steps.0.insert(0, 1);
    }
    Ok(false)
}

fn main() {
    let mut p = Pair { first: Some(Steps(vec![2, 4])), sum: 1 };
    println!("{:?} {p:?}", p.once());
    println!("{:?} {p:?}", p.once());
    println!("{:?} {p:?}", p.matched());
    println!("{:?} {p:?}", p.matched());
    println!("{:?} {p:?}", p.matched());
    println!("{:?} {p:?}", p.matched());
    println!("{:?} {p:?}", p.matched());
    let mut q = Pair { first: Some(Steps(vec![7])), sum: 0 };
    println!("{:?} {q:?}", q.matched());
    let mut empty = Pair { first: Some(Steps(vec![])), sum: 0 };
    println!("{:?} {empty:?}", empty.once());
    let mut s = State::Running { steps: Steps(vec![1, 6]), count: 0 };
    for _ in 0..4 {
        println!("{:?} {s:?}", drive(&mut s));
    }
}
