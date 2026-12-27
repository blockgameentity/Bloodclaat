//! What writes its own `Clone` and does more in it than copy, alone and in an `Option`: each clone runs it.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct Shared {
    users: AtomicUsize,
}

struct User<T> {
    shared: Arc<Shared>,
    tag: T,
}

impl<T: Clone> Clone for User<T> {
    fn clone(&self) -> Self {
        self.shared.users.fetch_add(1, Ordering::SeqCst);
        Self { shared: self.shared.clone(), tag: self.tag.clone() }
    }
}

impl<T> Drop for User<T> {
    fn drop(&mut self) {
        let left = self.shared.users.fetch_sub(1, Ordering::SeqCst) - 1;
        println!("{left} left");
    }
}

struct Port<T>(Option<User<T>>);

impl<T: Clone> Clone for Port<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

struct Seal {
    copies: u32,
}

impl Clone for Seal {
    fn clone(&self) -> Self {
        println!("copy {}", self.copies + 1);
        Seal { copies: self.copies + 1 }
    }
}

fn main() {
    let shared = Arc::new(Shared { users: AtomicUsize::new(1) });
    let port = Port(Some(User { shared: shared.clone(), tag: 7u8 }));
    let other = port.clone();
    println!("{} {}", shared.users.load(Ordering::SeqCst), other.0.as_ref().map_or(0, |u| u.tag));
    let none = Port::<u8>(None).clone();
    println!("{}", none.0.is_none());
    drop(port);
    println!("{}", shared.users.load(Ordering::SeqCst));
    drop(other);
    println!("{}", shared.users.load(Ordering::SeqCst));

    let seal = Some(Seal { copies: 0 });
    let again = seal.clone().clone();
    println!("{}", again.map_or(0, |s| s.copies));
}
