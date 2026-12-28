// A closure given to a method of Option or Result that takes a value with drop work, as
// aws-smithy-runtime-api's finalize_result: `result.map_err(|e| told(e, &self.phase, response))`. What the
// closure took ends in it, or once the method is through where it does not run.
struct Response(&'static str);
impl Drop for Response { fn drop(&mut self) { println!("  end of {}", self.0); } }

#[derive(Debug, Clone, Copy)]
enum Phase { Sent, Read }
struct Told { text: String, response: Option<Response> }
struct Context { phase: Phase, response: Option<Response> }

fn into_told(e: u32, phase: &Phase, response: Option<Response>) -> Told { Told { text: format!("{e} in {phase:?}"), response } }

impl Context {
    fn finalize(&mut self, result: Result<String, u32>) -> Result<String, Told> {
        let response = self.response.take();
        result.map_err(|error| into_told(error, &self.phase, response))
    }
}

fn size(r: Response) -> usize { r.0.len() }

fn asked(n: Option<u32>, r: Response) -> Option<usize> {
    let out = n.map(|n| { let own = size(r); own + n as usize });
    println!("  asked");
    out
}

fn chained(n: Result<u32, String>, r: Response) -> Result<Response, String> {
    n.and_then(|n| if n > 2 { Ok(r) } else { Err(format!("{n} is small")) })
}

fn or_other(found: Option<Response>, spare: Response) -> Response { found.unwrap_or_else(|| spare) }

fn or_error(found: Option<u8>, why: Response) -> Result<u8, Response> { found.ok_or_else(|| why) }

fn made() -> Result<u32, u32> { println!("  made"); Err(7) }

fn recovered(r: Response) -> Result<u32, String> { made().or_else(move |e| { println!("  {e} with {}", r.0); if e > 5 { Ok(e) } else { Err("no".to_string()) } }) }

fn main() {
    let mut a = Context { phase: Phase::Sent, response: Some(Response("a")) };
    println!("{:?}", a.finalize(Ok("fine".to_string())).ok());
    let mut b = Context { phase: Phase::Read, response: Some(Response("b")) };
    if let Err(t) = b.finalize(Err(3)) { println!("{} {}", t.text, t.response.is_some()); }
    println!("{:?}", asked(Some(2), Response("cc")));
    println!("{:?}", asked(None, Response("d")));
    println!("{:?}", chained(Ok(3), Response("e")).map(|r| r.0));
    println!("{:?}", chained(Ok(1), Response("f")).map(|r| r.0));
    println!("{:?}", chained(Err("was".to_string()), Response("g")).map(|r| r.0));
    println!("{}", or_other(Some(Response("h")), Response("i")).0);
    println!("{}", or_other(None, Response("j")).0);
    println!("{:?}", or_error(Some(1), Response("k")).map_err(|r| r.0));
    println!("{:?}", or_error(None, Response("l")).map_err(|r| r.0));
    println!("{:?}", recovered(Response("m")));
}
