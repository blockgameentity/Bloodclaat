use std::collections::HashMap;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pool {
    held: Vec<Noisy>,
    by_id: HashMap<u32, Noisy>,
}

impl Pool {
    fn make(&self, n: u32) -> Result<Noisy, u32> {
        if n > 5 { Err(n) } else { Ok(Noisy(n)) }
    }

    fn removed(&mut self, id: u32) {
        if self.by_id.remove(&id).is_some() {
            println!("removed {id}");
        }
        println!("after {id}");
    }

    fn matched(&mut self, id: u32) -> u32 {
        match self.by_id.remove(&id) {
            Some(n) if n.0 > 100 => 1,
            Some(_) => {
                println!("kept until the end");
                2
            }
            None => 3,
        }
    }

    fn popped(&mut self) -> u32 {
        let got = match self.held.pop() {
            Some(n) => n.0,
            None => return 0,
        };
        println!("popped {got}");
        got
    }

    fn made(&self, n: u32) -> Result<u32, u32> {
        match self.make(n) {
            Ok(v) => println!("made {}", v.0),
            Err(e) => return Err(e),
        }
        println!("after made");
        Ok(n)
    }

    fn left(&mut self, id: u32, n: u32) -> Result<u32, u32> {
        match self.by_id.remove(&id) {
            Some(taken) if taken.0 > 100 => return Ok(taken.0),
            Some(_) => {
                let made = self.make(n)?;
                if made.0 == 0 {
                    return Ok(9);
                }
                println!("arm ends");
            }
            None => println!("nothing"),
        }
        println!("still held");
        Ok(n)
    }

    fn lets(&mut self) -> bool {
        let Some(n) = self.held.pop() else { return false };
        println!("got {}", n.0);
        true
    }
}

fn main() {
    let mut pool = Pool { held: vec![Noisy(10), Noisy(11)], by_id: HashMap::new() };
    for i in 1..5 {
        pool.by_id.insert(i, Noisy(i));
    }
    pool.removed(1);
    pool.removed(9);
    println!("{}", pool.matched(2));
    println!("{}", pool.matched(9));
    println!("{}", pool.popped());
    println!("{:?}", pool.made(3));
    println!("{:?}", pool.made(7));
    println!("{}", pool.lets());
    println!("{}", pool.lets());
    println!("{}", pool.popped());
    pool.held.clear();
    pool.by_id.remove(&3);
    pool.by_id.remove(&4);
    for n in [7, 0, 2] {
        pool.by_id.insert(20, Noisy(20 + n));
        println!("{:?}", pool.left(20, n));
    }
    println!("{:?}", pool.left(99, 1));
    println!("end");
}
