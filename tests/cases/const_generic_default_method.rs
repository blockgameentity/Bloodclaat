// A default method that needs effects, called on types with const generics: it is a function of the copy for
// each number, beside a trait that has a block for each number.
struct Clock<const HOURS: u8>;

trait Step {
    fn step(&self, n: u8) -> u8;
    fn run(&self, n: u8) -> u8 {
        println!("run");
        self.step(n) + 1
    }
}

impl<const HOURS: u8> Step for Clock<HOURS> {
    fn step(&self, n: u8) -> u8 {
        println!("{n} of {HOURS}");
        n % HOURS
    }
}

trait Named {
    fn name(&self) -> &'static str;
    fn say(&self) {
        println!("{}", self.name());
    }
}

impl Named for Clock<12> {
    fn name(&self) -> &'static str {
        "half"
    }
}

impl Named for Clock<24> {
    fn name(&self) -> &'static str {
        "whole"
    }
}

fn twice(of: &impl Step, n: u8) -> u8 {
    of.run(n) + of.run(n + 1)
}

fn main() {
    println!("{}", Clock::<24>.step(25));
    println!("{}", Clock::<24>.run(25));
    let half = Clock::<12>;
    println!("{}", Step::run(&half, 25));
    println!("{}", twice(&half, 11));
    half.say();
    Clock::<24>.say();
}
