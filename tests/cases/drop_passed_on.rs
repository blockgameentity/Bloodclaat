struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn look(n: Noisy) -> u32 {
    println!("look {}", n.0);
    n.0
}

fn main() {
    let a = Some(Noisy(1)).map(|n| {
        println!("in {}", n.0);
        n.0
    });
    println!("= {:?}", a);
    let b = Some(Noisy(2)).map(look);
    println!("= {:?}", b);
    let c = Some(Noisy(3)).map(|n| n);
    println!("held {}", c.is_some());
    let d: Result<Noisy, u32> = Ok(Noisy(4));
    let e = d.and_then(|n| if n.0 > 0 { Err(n.0) } else { Ok(n) });
    println!("= {}", e.is_err());
    let g: Result<u32, Noisy> = Err(Noisy(6));
    let h = g.map_err(|n| n.0);
    println!("= {:?}", h);
    let i: Result<u32, Noisy> = Err(Noisy(7));
    println!("= {}", i.unwrap_or_else(look));
    println!("after");
}
