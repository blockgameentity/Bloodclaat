use base::Steps;

pub struct Twos(pub u32);

impl Steps for Twos {
    fn step(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(2)
    }
}

pub fn run() -> String {
    let mut a = base::Down(4);
    let mut b = Twos(3);
    let c = base::first_of(Twos(1));
    let mut d = base::Down(5);
    let e = base::second_of(&mut d);
    format!("{} {} {c} {e}", a.total(), b.total())
}
