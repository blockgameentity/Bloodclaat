// A program that spawns functions of its dependency, async and not.

#[tokio::main]
async fn main() {
    let task = tokio::spawn(work::later(10, 21));
    println!("{}", task.await.unwrap());
    let said = tokio::spawn(work::say(7));
    said.await.unwrap();
    let thread = std::thread::spawn(work::answer);
    println!("{}", thread.join().unwrap());
}
