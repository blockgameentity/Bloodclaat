use std::sync::Arc;
struct Shader { name: String }
impl Drop for Shader {
    fn drop(&mut self) { println!("drop {}", self.name); }
}
fn submit(job: Box<dyn FnOnce() + Send>, run: bool) {
    if run {
        job();
        println!("ran");
    }
    println!("submitted");
}
fn build(name: &str, run: bool) {
    let held = Arc::new(Shader { name: name.to_string() });
    submit(Box::new(move || println!("job {}", held.name)), run);
    println!("end {name}");
}
fn main() {
    build("called", true);
    build("uncalled", false);
}
