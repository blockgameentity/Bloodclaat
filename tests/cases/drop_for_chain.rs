// A `for` over an owned list and another after it, left early and gone through.
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Part {
    fn number(&self) -> u32;
}

impl Part for Noisy {
    fn number(&self) -> u32 {
        self.0
    }
}

fn more(from: u32) -> Vec<Box<dyn Part>> {
    println!("more");
    vec![Box::new(Noisy(from)), Box::new(Noisy(from + 1))]
}

fn register(part: Box<dyn Part>, limit: u32) -> Result<(), String> {
    if part.number() > limit {
        return Err(format!("{} is too much", part.number()));
    }
    println!("item {}", part.number());
    Ok(())
}

fn all(limit: u32) -> Result<u32, String> {
    for part in [Box::new(Noisy(1)) as Box<dyn Part>, Box::new(Noisy(2))].into_iter().chain(more(3)) {
        register(part, limit)?;
    }
    Ok(limit)
}

fn main() {
    println!("{:?}", all(9));
    println!("{:?}", all(1));
    println!("{:?}", all(3));
    for n in vec![Noisy(20), Noisy(21)].into_iter().chain(vec![Noisy(22)].into_iter()) {
        if n.0 == 21 {
            break;
        }
        println!("turn {}", n.0);
    }
    println!("end");
}
