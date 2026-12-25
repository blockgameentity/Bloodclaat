//! A slice answered of a field behind an `Option`, empty where there is none.

struct Spec {
    literals: Vec<[u32; 2]>,
}

struct Module {
    spec: Option<Spec>,
}

impl Module {
    fn literals(&self) -> &[[u32; 2]] {
        self.spec.as_ref().map_or(&[], |s| s.literals.as_slice())
    }
}

pub fn run() -> String {
    let a = Module { spec: Some(Spec { literals: vec![[1, 2]] }) };
    let b = Module { spec: None };
    format!("{:?} {:?} {}", a.literals(), b.literals(), a.literals().len())
}
