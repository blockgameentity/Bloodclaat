#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    Go,
    Stop,
}

impl std::ops::BitOr for Action {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        if matches!(self, x if x == rhs) {
            self
        } else {
            Self::Stop
        }
    }
}

fn main() {
    println!("{:?} {:?}", Action::Go | Action::Go, Action::Go | Action::Stop);
}
