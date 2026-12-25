trait Handle<Item, State = Self> {
    fn event(state: &mut State, item: Item);
}

trait Named {
    fn note(&mut self, item: u32);
}

struct Compositor;

impl<D> Handle<u32, D> for Compositor
where
    D: Handle<u32, D> + Named,
{
    fn event(state: &mut D, item: u32) {
        state.note(item);
    }
}

impl<D> Handle<u8, D> for Compositor
where
    D: Handle<u8, D> + Named,
{
    fn event(state: &mut D, item: u8) {
        state.note(100 + item as u32);
    }
}

struct App {
    seen: Vec<u32>,
}

impl Named for App {
    fn note(&mut self, item: u32) {
        self.seen.push(item);
    }
}

impl Handle<u32> for App {
    fn event(state: &mut App, item: u32) {
        <Compositor as Handle<u32, App>>::event(state, item)
    }
}

impl Handle<u8> for App {
    fn event(state: &mut App, item: u8) {
        <Compositor as Handle<u8, App>>::event(state, item)
    }
}

fn main() {
    let mut app = App { seen: Vec::new() };
    <App as Handle<u32>>::event(&mut app, 3);
    <App as Handle<u8>>::event(&mut app, 4);
    println!("{:?}", app.seen);
}
