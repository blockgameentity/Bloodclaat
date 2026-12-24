struct Guard {
    n: u32,
}

impl Drop for Guard {
    fn drop(&mut self) {
        println!("drop {}", self.n);
    }
}

fn make(n: u32) -> Result<Guard, u32> {
    println!("make {}", n);
    if n == 9 { Err(n) } else { Ok(Guard { n }) }
}

struct Log(u32);

macro_rules! begin {
    ($n:expr) => {{
        let _log = Log($n);
        &mut make(_log.0)?
    }};
}

fn used(n: u32) -> Result<u32, u32> {
    let g = begin!(n);
    g.n += 1;
    let h = begin!(n + 1);
    if n > 4 {
        println!("early");
        return Ok(g.n);
    }
    println!("end of used {}", h.n);
    Ok(g.n + h.n)
}

fn plain(n: u32) -> u32 {
    let v = {
        let a = n + 1;
        &Guard { n: a }
    };
    println!("plain {}", v.n);
    v.n
}

fn main() {
    println!("{:?}", used(1));
    println!("{:?}", used(5));
    println!("{:?}", used(8));
    println!("{}", plain(20));
}
