use std::sync::Arc;
struct Plan { name: String }
impl Drop for Plan {
    fn drop(&mut self) { println!("drop {}", self.name); }
}
fn submit(job: Box<dyn FnOnce() + Send>, run: bool) {
    if run { job() }
    println!("submitted");
}
fn made(queued: bool, run: bool) {
    let plan = Arc::new(Plan { name: format!("p{queued}{run}") });
    let job_plan = Arc::clone(&plan);
    let job = move || println!("job {}", job_plan.name);
    if queued {
        submit(Box::new(job), run);
    } else {
        std::thread::spawn(job).join().unwrap();
    }
    println!("end {}", plan.name);
}
fn main() {
    made(true, true);
    made(true, false);
    made(false, false);
}
