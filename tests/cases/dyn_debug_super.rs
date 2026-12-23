use std::fmt::Debug;
use std::sync::Arc;

trait ObjectData: Debug + Send + Sync { fn id(&self) -> u32; }

#[derive(Debug)]
struct A { n: u32 }
impl ObjectData for A { fn id(&self) -> u32 { self.n } }
#[derive(Debug)]
struct B;
impl ObjectData for B { fn id(&self) -> u32 { 9 } }

#[derive(Debug)]
struct Held { data: Arc<dyn ObjectData>, k: u32 }

pub fn run() -> String {
    let a: Arc<dyn ObjectData> = Arc::new(A { n: 3 });
    let h = Held { data: a.clone(), k: 1 };
    let o: Option<Arc<dyn ObjectData>> = Some(Arc::new(B));
    format!("{a:?} {h:?} {o:?} {}", h.data.id() + h.k)
}
