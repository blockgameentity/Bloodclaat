struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn keep(x: &Option<Noisy>) -> u32 {
    x.as_ref().map_or(0, |n| n.0)
}

fn set(held: Option<Noisy>, taken: bool) {
    match held {
        Some(n) if n.0 > 5 => println!("large {}", n.0),
        Some(_) => {
            let made = Some(3u32).and_then(|m| {
                let result = match m {
                    3 => Some(Noisy(m + 10)),
                    _ => None,
                };
                result
            });
            println!("made {}", keep(&made));
        }
        None => println!("none {taken}"),
    }
}

fn main() {
    set(Some(Noisy(1)), true);
    set(Some(Noisy(9)), false);
    set(None, true);
}
