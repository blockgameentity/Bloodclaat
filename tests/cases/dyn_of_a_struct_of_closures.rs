//! A trait implemented for a struct over what can be called, whose values are kept behind a `dyn`: as aws-sdk-s3's
//! `RequestChecksumInterceptor<AP, CM>`, given two closures and made an `Arc<dyn Intercept>`.
use std::fmt;
use std::sync::Arc;

pub struct Request {
    headers: Vec<(String, String)>,
}

pub struct Settings {
    presigned: bool,
}

pub trait Intercept: fmt::Debug {
    fn name(&self) -> &'static str;
    fn before(&self, _input: &str, _cfg: &mut Settings) -> Result<(), String> {
        Ok(())
    }
    fn change(&self, _request: &mut Request, _cfg: &mut Settings) -> Result<(), String> {
        Ok(())
    }
}

pub struct Checksums<AP, CM> {
    algorithm_provider: AP,
    checksum_mutator: CM,
}

impl<AP, CM> fmt::Debug for Checksums<AP, CM> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Checksums").finish()
    }
}

impl<AP, CM> Checksums<AP, CM> {
    pub fn new(algorithm_provider: AP, checksum_mutator: CM) -> Self {
        Self { algorithm_provider, checksum_mutator }
    }
}

impl<AP, CM> Intercept for Checksums<AP, CM>
where
    AP: Fn(&str) -> (Option<String>, bool) + Send + Sync,
    CM: Fn(&mut Request, &Settings) -> Result<bool, String> + Send + Sync,
{
    fn name(&self) -> &'static str {
        "Checksums"
    }
    fn before(&self, input: &str, _cfg: &mut Settings) -> Result<(), String> {
        let (algorithm, required) = (self.algorithm_provider)(input);
        println!("{algorithm:?} {required}");
        if required && algorithm.is_none() { Err(format!("none for {input}")) } else { Ok(()) }
    }
    fn change(&self, request: &mut Request, cfg: &mut Settings) -> Result<(), String> {
        let set = (self.checksum_mutator)(request, cfg)?;
        if set || cfg.presigned {
            return Ok(());
        }
        cfg.presigned = true;
        request.headers.push(("checksum".to_string(), "made".to_string()));
        Ok(())
    }
}

#[derive(Debug)]
struct Quiet;

impl Intercept for Quiet {
    fn name(&self) -> &'static str {
        "Quiet"
    }
}

#[derive(Clone, Debug)]
pub struct Shared {
    of: Arc<dyn Intercept>,
}

impl Shared {
    pub fn new(of: impl Intercept + 'static) -> Self {
        Shared { of: Arc::new(of) }
    }
}

fn run(all: &[Shared], input: &str) {
    let mut request = Request { headers: vec![("host".to_string(), "x".to_string())] };
    let mut cfg = Settings { presigned: false };
    for one in all {
        let before = one.of.before(input, &mut cfg);
        let change = one.of.change(&mut request, &mut cfg);
        println!("{} {before:?} {change:?} {:?} {}", one.of.name(), request.headers, cfg.presigned);
    }
}

fn main() {
    let prefix = String::from("sha-");
    let all = vec![
        Shared::new(Checksums::new(
            |input: &str| (None, input.is_empty()),
            |request: &mut Request, _cfg: &Settings| {
                request.headers.push(("seen".to_string(), "yes".to_string()));
                Ok(request.headers.len() > 2)
            },
        )),
        Shared::new(Quiet),
        Shared::new(Checksums::new(
            move |input: &str| (Some(format!("{prefix}{input}")), true),
            |request: &mut Request, cfg: &Settings| if cfg.presigned { Err(format!("{} too late", request.headers.len())) } else { Ok(false) },
        )),
    ];
    run(&all, "256");
    run(&all[..1], "");
    println!("{:?}", all[0].clone());
}
