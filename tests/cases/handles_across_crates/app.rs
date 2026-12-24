use jobs::Job;

fn read(job: *const Job) -> u64 {
    // SAFETY: not ended yet.
    unsafe { (*job).number }
}

pub fn run() -> String {
    let job = jobs::make(41);
    let at = job as usize;
    let got = read(at as *const Job) + 1;
    // SAFETY: not used again.
    unsafe { jobs::end(job) };
    format!("{got}")
}
