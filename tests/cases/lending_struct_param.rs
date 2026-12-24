// A struct that only lends its parameter, handed by value to a trait method that does not read it,
// as tracing-subscriber's `Context` to `on_follows_from`: its end drops nothing of the parameter's.
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

struct Context<'a, S> {
    subscriber: Option<&'a S>,
    filter: u32,
}

trait Layer<S> {
    fn follows(&self, n: u32, ctx: Context<'_, S>);
}

struct Quiet;

impl Layer<Noisy> for Quiet {
    fn follows(&self, n: u32, _ctx: Context<'_, Noisy>) {
        println!("follows {n}");
    }
}

fn run(layer: &Quiet, held: &Noisy) {
    layer.follows(2, Context { subscriber: None::<&Noisy>, filter: 3 });
    println!("{}", held.name);
}

fn main() {
    let held = Noisy { name: String::from("held") };
    run(&Quiet, &held);
}
