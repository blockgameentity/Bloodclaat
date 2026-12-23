// Statics that hold slices, and statics that name each other in a circle, as the interfaces of the
// Wayland protocols do.

#[derive(Debug, Clone, Copy)]
enum Kind {
    Int,
    NewId,
}

struct Message {
    name: &'static str,
    kinds: &'static [Kind],
    child: Option<&'static Interface>,
    args: &'static [&'static Interface],
}

struct Interface {
    name: &'static str,
    version: u32,
    requests: &'static [Message],
}

static ANONYMOUS: Interface = Interface { name: "<anonymous>", version: 0, requests: &[] };

static DISPLAY: Interface = Interface {
    name: "display",
    version: 1,
    requests: &[
        Message { name: "sync", kinds: &[Kind::NewId], child: Some(&CALLBACK), args: &[] },
        Message { name: "registry", kinds: &[Kind::NewId, Kind::Int], child: Some(&REGISTRY), args: &[&ANONYMOUS, &DISPLAY] },
    ],
};

static CALLBACK: Interface = Interface { name: "callback", version: 1, requests: &[] };

static REGISTRY: Interface = Interface {
    name: "registry",
    version: 2,
    requests: &[Message { name: "back", kinds: &[], child: Some(&DISPLAY), args: &[&REGISTRY] }],
};

fn describe(interface: &'static Interface) {
    println!("{} v{} with {}", interface.name, interface.version, interface.requests.len());
    for message in interface.requests {
        print!("  {} {:?}", message.name, message.kinds);
        if let Some(child) = message.child {
            print!(" makes {}", child.name);
        }
        for arg in message.args {
            print!(" takes {}", arg.name);
        }
        println!();
    }
}

fn main() {
    describe(&DISPLAY);
    describe(&REGISTRY);
    describe(&ANONYMOUS);
    let next = DISPLAY.requests[1].child;
    if let Some(next) = next {
        describe(next);
    }
    match DISPLAY.requests.get(0) {
        Some(message) => println!("{}", message.name),
        None => println!("none"),
    }
}
