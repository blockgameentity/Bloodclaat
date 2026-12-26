//! A trait that declares its methods to answer `impl Future<Output = T> + Send`, as a public trait
//! does instead of an `async fn`, and impls that write the `async fn`.

use std::future::Future;

pub trait Facts: Send {
    fn name(&self, id: u32) -> impl Future<Output = Result<String, String>> + Send;
    fn is_teacher(&self, id: u32, of: Option<&str>) -> impl std::future::Future<Output = Result<bool, String>> + Send;
    fn note(&mut self, text: String) -> impl Future<Output = ()> + Send;
}

struct Stub {
    names: Vec<String>,
    notes: Vec<String>,
}

struct Down;

impl Facts for Stub {
    async fn name(&self, id: u32) -> Result<String, String> {
        self.names.get(id as usize).cloned().ok_or_else(|| format!("no {id}"))
    }
    async fn is_teacher(&self, id: u32, of: Option<&str>) -> Result<bool, String> {
        let name = self.name(id).await?;
        Ok(of.is_some_and(|o| name.starts_with(o)))
    }
    async fn note(&mut self, text: String) {
        self.notes.push(text);
    }
}

impl Facts for Down {
    async fn name(&self, _id: u32) -> Result<String, String> { Err("down".to_string()) }
    async fn is_teacher(&self, _id: u32, _of: Option<&str>) -> Result<bool, String> { Ok(false) }
    async fn note(&mut self, text: String) { println!("lost {text}"); }
}

async fn gate<F: Facts>(facts: &mut F, id: u32) -> Result<String, String> {
    let name = facts.name(id).await?;
    if !facts.is_teacher(id, Some("A")).await? {
        facts.note(format!("{name} refused")).await;
        return Err(format!("{name} may not"));
    }
    facts.note(format!("{name} let in")).await;
    Ok(name)
}

async fn all() {
    let mut stub = Stub { names: vec!["Ann".to_string(), "Bo".to_string()], notes: Vec::new() };
    for id in 0..3 {
        println!("{:?}", gate(&mut stub, id).await);
    }
    println!("{:?} {:?}", stub.notes, stub.is_teacher(1, None).await);
    let mut down = Down;
    println!("{:?}", gate(&mut down, 0).await);
    down.note("this".to_string()).await;
}

fn main() {
    futures::executor::block_on(all());
}
