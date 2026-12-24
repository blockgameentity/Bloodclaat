struct Countdown {
    left: u32,
}

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        println!("step {}", self.left);
        self.left -= 1;
        Some(self.left)
    }
}

struct Three;

impl IntoIterator for Three {
    type Item = u32;
    type IntoIter = Countdown;
    fn into_iter(self) -> Countdown {
        Countdown { left: 3 }
    }
}

fn counted(c: Countdown) -> usize {
    c.count()
}

fn walked(c: Countdown) -> u32 {
    let mut sum = 0;
    for x in c {
        sum = sum * 10 + x;
    }
    sum
}

fn converted() -> u32 {
    let mut sum = 0;
    for x in Three {
        sum = sum * 10 + x;
    }
    sum
}

fn main() {
    println!("{}", counted(Countdown { left: 2 }));
    println!("{}", walked(Countdown { left: 3 }));
    println!("{}", converted());
}
