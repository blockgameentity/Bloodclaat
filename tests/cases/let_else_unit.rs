#[derive(Clone, Copy)]
enum Gate {
    Shut,
    Open,
}

fn pass(g: Gate) -> u32 {
    let Gate::Open = g else { return 1 };
    2
}

fn main() {
    for g in [Gate::Shut, Gate::Open] {
        println!("{}", pass(g));
    }
}
