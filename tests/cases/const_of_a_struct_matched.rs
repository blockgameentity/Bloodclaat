#[derive(Clone, Copy, PartialEq, Eq)]
struct Factor(i32);

impl Factor {
    const ZERO: Factor = Factor(0);
    const ONE: Factor = Factor(1);
    const SRC1: Factor = Factor(15);
    const SRC1_ALPHA: Factor = Factor(17);
}

fn dual(f: Factor) -> bool {
    matches!(f, Factor::SRC1 | Factor::SRC1_ALPHA)
}

fn name(f: Factor) -> &'static str {
    match f {
        Factor::ZERO => "zero",
        Factor::ONE => "one",
        _ if dual(f) => "dual",
        _ => "other",
    }
}

fn main() {
    for n in [0, 1, 15, 16, 17] {
        println!("{} {}", dual(Factor(n)), name(Factor(n)));
    }
}
