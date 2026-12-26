//! A trait's method called on what a struct holds by `&mut`, where the trait is there for a `&mut` too, as futures'
//! `Next` asks its stream whether it is at an end.
pub trait Ended {
    fn ended(&self) -> bool;
    fn left(&self) -> u32;
}

pub struct Few {
    left: u32,
}

impl Ended for Few {
    fn ended(&self) -> bool {
        self.left == 0
    }
    fn left(&self) -> u32 {
        self.left
    }
}

impl<E: ?Sized + Ended> Ended for &mut E {
    fn ended(&self) -> bool {
        <E as Ended>::ended(&**self)
    }
    fn left(&self) -> u32 {
        <E as Ended>::left(&**self)
    }
}

pub struct Next<'a, St: ?Sized> {
    feed: &'a mut St,
}

pub trait Done {
    fn done(&self) -> bool;
    fn again(&self) -> u32;
}

impl<St: ?Sized + Ended> Done for Next<'_, St> {
    fn done(&self) -> bool {
        self.feed.ended()
    }
    fn again(&self) -> u32 {
        if self.feed.ended() { 0 } else { self.feed.left() + 1 }
    }
}

fn main() {
    let mut few = Few { left: 2 };
    loop {
        let next = Next { feed: &mut few };
        println!("{} {}", next.done(), next.again());
        if next.done() {
            break;
        }
        few.left -= 1;
    }
}
