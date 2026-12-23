// Let chains that take a value with drop work: it ends with the block, or at once where a later
// condition fails, on every way out.
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn make(n: u32) -> Option<Noisy> {
    println!("make {n}");
    if n % 5 == 4 {
        None
    } else {
        Some(Noisy(n))
    }
}

fn after_a_test(go: bool, n: u32) {
    if go
        && let Some(x) = make(n)
    {
        println!("in {}", x.0);
    }
    println!("after");
}

fn before_a_test(n: u32) {
    if let Some(x) = make(n)
        && x.0 % 2 == 0
    {
        println!("even {}", x.0);
    }
    println!("after");
}

fn two(n: u32, m: u32) {
    if let Some(x) = make(n)
        && let Some(y) = make(m)
        && x.0 < y.0
    {
        println!("ordered {} {}", x.0, y.0);
    }
    println!("after");
}

fn check(n: u32) -> Result<(), u32> {
    if n > 2 { Err(n) } else { Ok(()) }
}

fn leaving(n: u32) -> Result<u32, u32> {
    if n > 0
        && let Some(x) = make(n)
    {
        check(x.0)?;
        if x.0 == 1 {
            return Ok(10);
        }
        println!("stayed {}", x.0);
    }
    Ok(0)
}

fn looped() {
    for n in 0..8 {
        if n != 2
            && let Some(x) = make(n)
            && x.0 != 1
        {
            if x.0 == 3 {
                continue;
            }
            if x.0 == 6 {
                break;
            }
            println!("turn {}", x.0);
        }
        println!("end {n}");
    }
}

fn main() {
    after_a_test(true, 1);
    after_a_test(false, 1);
    after_a_test(true, 4);
    before_a_test(2);
    before_a_test(3);
    two(1, 2);
    two(7, 3);
    two(4, 1);
    two(1, 4);
    for n in 0..5 {
        println!("{:?}", leaving(n));
    }
    looped();
}
