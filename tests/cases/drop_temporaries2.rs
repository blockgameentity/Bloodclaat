use std::collections::HashMap;
use std::sync::{Mutex, Arc};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Books {
    by_id: HashMap<u32, Noisy>,
    bytes: u32,
}

enum Built {
    Done(Option<Noisy>, Noisy),
    Failed,
}

fn make(n: u32) -> Built {
    if n == 0 { Built::Failed } else { Built::Done(Some(Noisy("inner")), Noisy("other")) }
}

fn forget(books: &Mutex<Books>, id: u32) {
    let mut reg = books.lock().unwrap();
    if reg.by_id.remove(&id).is_some() {
        reg.bytes -= 1;
        println!("removed {}", reg.bytes);
    }
    println!("end forget");
}

fn done(n: u32) -> bool {
    matches!(make(n), Built::Done(Some(_), _))
}

fn pair(some: bool) -> Option<(Noisy, Noisy)> {
    if some { Some((Noisy("layout"), Noisy("sets"))) } else { None }
}

fn prepare(some: bool) -> Result<u32, String> {
    let (layout, _) = pair(some).ok_or("no layout")?;
    println!("have {}", layout.0);
    Ok(1)
}

fn view(n: u32) -> Result<Noisy, Noisy> {
    if n == 0 { Err(Noisy("error")) } else { Ok(Noisy("view")) }
}

fn insert(n: u32) -> Option<u32> {
    let _outer = Noisy("outer");
    let v = view(n).ok()?;
    println!("got {}", v.0);
    Some(n)
}

fn main() {
    let books = Mutex::new(Books { by_id: HashMap::new(), bytes: 5 });
    books.lock().unwrap().by_id.insert(1, Noisy("entry"));
    forget(&books, 1);
    forget(&books, 1);
    println!("{}", done(1));
    println!("{}", done(0));
    println!("{:?}", prepare(true));
    println!("{:?}", prepare(false));
    println!("{:?}", insert(1));
    println!("{:?}", insert(0));
}
