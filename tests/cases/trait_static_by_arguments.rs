// `<CompositorState as Dispatch<I, U, D>>::child` says which impl only by the trait's arguments:
// neither a parameter nor the answer of the function names `I` or `U`.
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

struct Surface;
struct Seat;
struct Output;

struct CompositorState;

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

impl<D: Counted> Dispatch<Surface, u8, D> for CompositorState {
    fn event(state: &mut D, data: &u8, _proxy: &Surface) -> u32 {
        state.add(u32::from(*data))
    }
}

impl<D: Counted> Dispatch<Seat, u16, D> for CompositorState {
    fn event(state: &mut D, data: &u16, _proxy: &Seat) -> u32 {
        state.add(10 * u32::from(*data))
    }
}

impl<D: Counted> Dispatch<Output, u8, D> for CompositorState {
    fn event(state: &mut D, data: &u8, _proxy: &Output) -> u32 {
        state.add(100 * u32::from(*data))
    }
    fn child(opcode: u16, handle: &Handle<D>) -> u32 {
        2000 + u32::from(opcode) + handle.base
    }
}

// The program's own type hands on to the delegate, as `delegate_dispatch!` writes it.
impl Dispatch<Surface, u8> for App {
    fn event(state: &mut App, data: &u8, proxy: &Surface) -> u32 {
        <CompositorState as Dispatch<Surface, u8, App>>::event(state, data, proxy)
    }
    fn child(opcode: u16, handle: &Handle<App>) -> u32 {
        <CompositorState as Dispatch<Surface, u8, App>>::child(opcode, handle)
    }
}

impl Dispatch<Seat, u16> for App {
    fn event(state: &mut App, data: &u16, proxy: &Seat) -> u32 {
        <CompositorState as Dispatch<Seat, u16, App>>::event(state, data, proxy)
    }
    fn child(opcode: u16, handle: &Handle<App>) -> u32 {
        100 + <CompositorState as Dispatch<Seat, u16, App>>::child(opcode, handle)
    }
}

fn through_bound<I, U, D: Dispatch<I, U>>(state: &mut D, data: &U, proxy: &I, handle: &Handle<D>) -> u32 {
    <D as Dispatch<I, U>>::event(state, data, proxy) + <D as Dispatch<I, U>>::child(7, handle)
}

fn main() {
    let mut app = App { seen: 0 };
    let handle: Handle<App> = Handle { base: 5, kept: std::marker::PhantomData };
    println!("{}", <CompositorState as Dispatch<Output, u8, App>>::child(1, &handle));
    println!("{}", <CompositorState as Dispatch<Output, u8, App>>::event(&mut app, &3, &Output));
    println!("{}", <App as Dispatch<Surface, u8>>::child(2, &handle));
    println!("{}", <App as Dispatch<Seat, u16>>::child(3, &handle));
    println!("{}", through_bound(&mut app, &4u8, &Surface, &handle));
    println!("{}", through_bound(&mut app, &5u16, &Seat, &handle));
}
