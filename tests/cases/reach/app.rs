use base::{Dog, Guard, Rod, Speak, Tag};

pub fn run() -> String {
    let pet: Box<dyn Speak> = Box::new(Dog);
    let kept = Guard(3);
    let out = format!("{} {} {}", pet.twice(), Tag(2), base::total(&[Rod(1), Rod(2)]));
    format!("{out} {}", kept.0)
}
