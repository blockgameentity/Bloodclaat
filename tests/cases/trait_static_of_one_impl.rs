trait Dispatch<I, U, State = Self> {
    fn event(state: &mut State, data: &U, proxy: &I) -> u32;
    fn child(opcode: u16, handle: &Handle<State>) -> u32 {
        u32::from(opcode) + handle.base
    }
}

struct Handle<S> {
    base: u32,
    kept: std::marker::PhantomData<S>,
}

struct Registry;
struct Seat;

struct RegistryState;

trait Counted {
    fn add(&mut self, n: u32) -> u32;
}

struct App {
    seen: u32,
}

impl Counted for App {
    fn add(&mut self, n: u32) -> u32 {
        self.seen += n;
        self.seen
    }
}

// One impl for the delegate, which keeps the trait's default.
impl<D: Counted> Dispatch<Registry, Seat, D> for RegistryState {
    fn event(state: &mut D, _data: &Seat, _proxy: &Registry) -> u32 {
        state.add(1)
    }
}

impl Dispatch<Registry, Seat> for App {
    fn event(state: &mut App, data: &Seat, proxy: &Registry) -> u32 {
        <RegistryState as Dispatch<Registry, Seat, App>>::event(state, data, proxy)
    }
    fn child(opcode: u16, handle: &Handle<App>) -> u32 {
        <RegistryState as Dispatch<Registry, Seat, App>>::child(opcode, handle)
    }
}

fn main() {
    let mut app = App { seen: 0 };
    let handle: Handle<App> = Handle { base: 5, kept: std::marker::PhantomData };
    println!("{}", <App as Dispatch<Registry, Seat>>::event(&mut app, &Seat, &Registry));
    println!("{}", <App as Dispatch<Registry, Seat>>::child(2, &handle));
}
