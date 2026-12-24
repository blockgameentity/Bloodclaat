//! `clone` of a value that holds a static of a circle, answered by a trait method: the field that
//! leads round names the static, so the copy borrows nothing.
pub struct Message {
    name: &'static str,
    child: Option<&'static Interface>,
    args: &'static [&'static Interface],
}

pub struct Interface {
    name: &'static str,
    requests: &'static [Message],
}

static DISPLAY: Interface = Interface {
    name: "display",
    requests: &[Message { name: "sync", child: Some(&CALLBACK), args: &[&CALLBACK, &DISPLAY] }],
};

static CALLBACK: Interface = Interface { name: "callback", requests: &[Message { name: "done", child: None, args: &[] }] };

#[derive(Clone)]
pub struct Id {
    number: u32,
    interface: &'static Interface,
}

pub struct Proxy {
    id: Id,
}

pub trait HasId {
    fn id(&self) -> Id;
}

impl HasId for Proxy {
    fn id(&self) -> Id {
        self.id.clone()
    }
}

fn keep(p: &Proxy, out: &mut Vec<Id>) {
    out.push(p.id());
}

fn main() {
    let mut kept = Vec::new();
    {
        let p = Proxy { id: Id { number: 1, interface: &DISPLAY } };
        keep(&p, &mut kept);
        keep(&p, &mut kept);
    }
    kept[1].number += 1;
    for id in &kept {
        let message = &id.interface.requests[0];
        let child = message.child.map(|c| c.requests[0].name);
        let args: Vec<&str> = message.args.iter().map(|a| a.name).collect();
        println!("{} {} {} {:?} {:?}", id.number, id.interface.name, message.name, child, args);
    }
}
