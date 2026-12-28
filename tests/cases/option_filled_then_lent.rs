// A `&mut dyn` out of an `Option` that the method fills first by hand, as the deferred signer of AWS event streams.
use std::fmt::Debug;

trait Sign: Debug {
    fn sign(&mut self, text: &str) -> Result<String, String>;
    fn sign_empty(&mut self) -> Option<String>;
}

#[derive(Debug)]
struct NoSign;

impl Sign for NoSign {
    fn sign(&mut self, text: &str) -> Result<String, String> {
        Ok(text.to_string())
    }
    fn sign_empty(&mut self) -> Option<String> {
        None
    }
}

#[derive(Debug)]
struct Counted {
    n: u32,
}

impl Sign for Counted {
    fn sign(&mut self, text: &str) -> Result<String, String> {
        self.n += 1;
        if text.is_empty() { Err("empty".to_string()) } else { Ok(format!("{text}#{}", self.n)) }
    }
    fn sign_empty(&mut self) -> Option<String> {
        self.n += 1;
        Some(format!("end#{}", self.n))
    }
}

#[derive(Debug)]
struct Deferred {
    waiting: Option<Vec<Box<dyn Sign>>>,
    signer: Option<Box<dyn Sign>>,
}

impl Deferred {
    fn acquire(&mut self) -> &mut dyn Sign {
        if self.signer.is_none() {
            self.signer = Some(self.waiting.take().expect("only taken once").pop().unwrap_or_else(|| Box::new(NoSign)));
        }
        self.signer.as_mut().unwrap().as_mut()
    }
}

impl Sign for Deferred {
    fn sign(&mut self, text: &str) -> Result<String, String> {
        self.acquire().sign(text)
    }
    fn sign_empty(&mut self) -> Option<String> {
        self.acquire().sign_empty()
    }
}

fn main() {
    let mut d = Deferred { waiting: Some(vec![Box::new(Counted { n: 0 })]), signer: None };
    println!("{:?} {:?} {:?}", d.sign("a"), d.sign(""), d.sign("b"));
    println!("{:?} {d:?}", d.sign_empty());
    let mut none = Deferred { waiting: Some(vec![]), signer: None };
    println!("{:?} {:?} {none:?}", none.sign("c"), none.sign_empty());
}
