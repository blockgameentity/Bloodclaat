use std::cell::Cell;

#[derive(Clone, Copy)]
enum Flow {
    Wait,
    Poll,
}

struct X11 {
    flow: Cell<Flow>,
    exit: Cell<Option<i32>>,
    turns: Cell<u32>,
}

struct Wayland {
    turns: Cell<u32>,
}

enum ActiveLoop {
    X(X11),
    W(Wayland),
}

impl X11 {
    fn flow(&self) -> u32 {
        match self.flow.get() {
            Flow::Wait => 0,
            Flow::Poll => 1,
        }
    }
}

impl ActiveLoop {
    fn turn(&self) {
        match self {
            ActiveLoop::X(x) => x.turns.set(x.turns.get() + 1),
            ActiveLoop::W(w) => w.turns.set(w.turns.get() + 1),
        }
    }

    fn stop(&self, code: i32) {
        if let ActiveLoop::X(x) = self {
            x.flow.set(Flow::Poll);
            x.exit.set(Some(code));
        }
    }

    fn report(&self) -> String {
        match self {
            ActiveLoop::X(x) => format!("x {} {} {:?}", x.turns.get(), x.flow(), x.exit.get()),
            ActiveLoop::W(w) => format!("w {}", w.turns.get()),
        }
    }
}

fn main() {
    let x = ActiveLoop::X(X11 { flow: Cell::new(Flow::Wait), exit: Cell::new(None), turns: Cell::new(0) });
    let w = ActiveLoop::W(Wayland { turns: Cell::new(5) });
    println!("{}", x.report());
    x.turn();
    x.turn();
    x.stop(3);
    w.turn();
    println!("{}", x.report());
    println!("{}", w.report());
}
