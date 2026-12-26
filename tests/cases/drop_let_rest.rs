//! What `_` leaves of a tuple that was just made is dropped as the `let` ends.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn pair(some: bool) -> Option<(Noisy, Noisy)> {
    if some { Some((Noisy("layout"), Noisy("sets"))) } else { None }
}

fn three() -> (Noisy, Noisy, Noisy) {
    (Noisy("a"), Noisy("b"), Noisy("c"))
}

fn prepare(some: bool) -> Result<u32, String> {
    let _outer = Noisy("outer");
    let (layout, _) = pair(some).ok_or("no layout")?;
    println!("have {}", layout.0);
    let (_, second, _) = three();
    println!("have {}", second.0);
    println!("end");
    Ok(1)
}

fn main() {
    println!("{:?}", prepare(true));
    println!("{:?}", prepare(false));
}
