//! A function that picks one of several counters as it runs and answers a `&mut` of it.

#[derive(Clone, Copy)]
pub enum Stage {
    Cs,
    Ms,
    Other,
}

#[derive(Default)]
pub struct Tally {
    cs_programs: usize,
    cs_emitted: usize,
    ms_programs: usize,
    ms_emitted: usize,
    programs: usize,
    emitted: usize,
}

fn counter(t: &mut Tally, stage: Stage, k: usize) -> &mut usize {
    let [a, b] = match stage {
        Stage::Cs => [&mut t.cs_programs, &mut t.cs_emitted],
        Stage::Ms => [&mut t.ms_programs, &mut t.ms_emitted],
        _ => [&mut t.programs, &mut t.emitted],
    };
    [a, b].into_iter().nth(k).expect("0 or 1")
}

pub fn run() -> String {
    let mut t = Tally::default();
    for (i, stage) in [Stage::Cs, Stage::Ms, Stage::Other, Stage::Ms].into_iter().enumerate() {
        *counter(&mut t, stage, 0) += 1;
        *counter(&mut t, stage, 1) += 10 + i;
    }
    *counter(&mut t, Stage::Cs, 1) = 7;
    let seen = *counter(&mut t, Stage::Ms, 1);
    let sum = *counter(&mut t, Stage::Cs, 0) + seen;
    format!("{} {} {} {} {} {} {seen} {sum}", t.cs_programs, t.cs_emitted, t.ms_programs, t.ms_emitted, t.programs, t.emitted)
}
