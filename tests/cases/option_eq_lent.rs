struct Slot<T> {
    held: Option<T>,
}

impl<T> Slot<T> {
    fn get(&self) -> Option<&T> {
        match self.held {
            Some(ref v) => Some(v),
            None => None,
        }
    }
}

impl<T: PartialEq> PartialEq for Slot<T> {
    fn eq(&self, other: &Slot<T>) -> bool {
        self.get() == other.get()
    }
}

fn main() {
    let a: Slot<String> = Slot { held: Some(String::from("x")) };
    let b: Slot<String> = Slot { held: Some(String::from("x")) };
    let c: Slot<String> = Slot { held: None };
    println!("{} {}", a == b, a == c);
}
