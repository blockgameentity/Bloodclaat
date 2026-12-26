// References answered out of a `match` on a number and out of an `Option` in a field.
#[derive(Debug, Clone)]
struct Cert {
    name: String,
}

struct Path<'a> {
    end: &'a Cert,
    between: [Option<Cert>; 3],
}

impl Path<'_> {
    fn get(&self, i: usize) -> &Cert {
        match i {
            0 => self.end,
            _ => self.between[i - 1].as_ref().unwrap(),
        }
    }
}

struct Dangling<T> {
    held: Option<T>,
}

impl<T> std::ops::Deref for Dangling<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.held.as_ref().unwrap()
    }
}

struct Engine(Option<Cert>);

impl Engine {
    fn get(&self, n: usize) -> Option<&Cert> {
        let engine = self.0.as_ref()?;
        if n > 3 {
            return None;
        }
        Some(engine)
    }
}

fn main() {
    let cert = |n: &str| Cert { name: n.to_string() };
    let end = cert("end");
    let path = Path { end: &end, between: [Some(cert("a")), Some(cert("b")), None] };
    println!("{:?} {} {}", path.get(0), path.get(1).name, path.get(2).name);
    let d = Dangling { held: Some(cert("held")) };
    println!("{} {}", d.name, d.held.is_some());
    let e = Engine(Some(cert("engine")));
    println!("{:?} {:?}", e.get(1), e.get(9).is_none());
}
