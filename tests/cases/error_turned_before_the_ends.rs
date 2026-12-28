// `?` turns an error into the function's own by its `From` before what is open ends, which here is closed by hand: each holds a value
// that is given on later. Both the `From` and the ends say so.
use std::task::Poll;

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("end {}", self.0);
    }
}

fn hand(loud: Loud) -> usize {
    println!("given {}", loud.0);
    loud.0.len()
}

#[derive(Debug)]
struct Fault {
    said: String,
}

impl From<String> for Fault {
    fn from(said: String) -> Self {
        println!("turned: {said}");
        Fault { said }
    }
}

impl From<Low> for Fault {
    fn from(low: Low) -> Self {
        println!("lifted: {}", low.0);
        Fault { said: format!("low {}", low.0) }
    }
}

#[derive(Debug, Clone, Copy)]
struct Low(u32);

fn step(n: u32, bad: u32) -> Result<(), String> {
    if n == bad { Err(format!("step {n}")) } else { Ok(()) }
}

fn level(n: u32, bad: u32) -> Result<u32, Low> {
    if n == bad { Err(Low(n)) } else { Ok(n) }
}

fn by_hand(bad: u32) -> Result<usize, Fault> {
    let first = Loud("first");
    let second = Loud("second");
    step(1, bad)?;
    let n = level(2, bad)?;
    let size = hand(second);
    step(3, bad)?;
    let m = level(4, bad)?;
    Ok(size + hand(first) + n as usize + m as usize)
}

struct Named {
    name: Option<String>,
}

fn named(of: &Named, bad: u32) -> Result<usize, Fault> {
    let open = Loud("open");
    step(5, bad)?;
    let name = of.name.as_ref().ok_or_else(|| {
        println!("no name");
        format!("none for {}", open.0)
    })?;
    Ok(name.len() + hand(open))
}

fn polled(from: Poll<Result<u32, String>>) -> Poll<Result<usize, Fault>> {
    let open = Loud("polled");
    let n = match from? {
        Poll::Ready(n) => n,
        Poll::Pending => return Poll::Pending,
    };
    Poll::Ready(Ok(n as usize + hand(open)))
}

fn waits(bad: u32) -> Result<u32, Fault> {
    let kept = Loud("kept");
    step(6, bad)?;
    let n = level(7, bad)?;
    Ok(n + kept.0.len() as u32)
}

fn main() {
    for from in [Poll::Pending, Poll::Ready(Ok(3)), Poll::Ready(Err("polled".to_owned()))] {
        println!("{:?}", polled(from).map_err(|f| f.said));
    }
    for bad in 0..8 {
        println!("{:?}", by_hand(bad).map_err(|f| f.said));
        println!("{:?}", named(&Named { name: (bad % 2 == 0).then(|| "x".to_owned()) }, bad).map_err(|f| f.said));
        println!("{:?}", waits(bad).map_err(|f| f.said));
    }
}
