//! A method written in another module than its type, with a struct of its own whose fields are
//! private to the body.
mod model {
    pub struct Analysis {
        pub frames: Vec<(u64, f64)>,
    }
    mod fault {
        use std::collections::HashMap;

        impl super::Analysis {
            pub fn lines(&self) -> String {
                #[derive(Default)]
                struct Role {
                    kinds: HashMap<u64, f64>,
                    total: f64,
                }
                struct Pair(u64, f64);
                let mut by: HashMap<u64, Role> = HashMap::new();
                for &(k, v) in &self.frames {
                    let p = Pair(k, v);
                    *by.entry(p.0 % 2).or_default().kinds.entry(p.0).or_default() += p.1;
                    by.entry(p.0 % 2).or_default().total += p.1;
                }
                format!("{} {} {:?}", by[&0].total, by[&1].total, by[&0].kinds.get(&2))
            }
        }
    }
}

pub fn run() -> String {
    model::Analysis { frames: vec![(1, 2.0), (2, 3.0), (3, 4.0)] }.lines()
}
