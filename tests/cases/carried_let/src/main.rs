struct Span {
    sec: i64,
    nsec: i64,
}

impl Span {
    const fn checked_add(self, rhs: Self) -> Option<Self> {
        if let Some(mut sec) = self.sec.checked_add(rhs.sec) {
            let mut nsec = self.nsec + rhs.nsec;
            if nsec >= 1000 {
                nsec -= 1000;
                if let Some(carried) = sec.checked_add(1) {
                    sec = carried;
                } else {
                    return None;
                }
            }
            Some(Self { sec, nsec })
        } else {
            None
        }
    }
}

fn show(s: Option<Span>) {
    match s {
        Some(s) => println!("{} {}", s.sec, s.nsec),
        None => println!("none"),
    }
}

fn main() {
    show(Span { sec: 1, nsec: 999 }.checked_add(Span { sec: 2, nsec: 2 }));
    show(Span { sec: i64::MAX, nsec: 999 }.checked_add(Span { sec: 0, nsec: 1 }));
    let mut n: u32 = 5;
    let mut steps = 0;
    while let Some(less) = n.checked_sub(2) {
        n = less;
        steps += 1;
    }
    println!("{n} {steps}");
    while let Some(mut less) = n.checked_add(3) {
        less += 1;
        n = less;
        if n > 20 {
            break;
        }
    }
    println!("{n}");
}
