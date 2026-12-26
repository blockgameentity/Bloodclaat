// A loop that ends with the value its `match` took out, and matches guarded by closures.
use std::os::unix::net::{UnixListener, UnixStream};
use std::io::{BufReader, Read, Write};
use std::path::Path;
use std::time::{Duration, Instant};

struct Monitor(BufReader<UnixStream>);

#[derive(Debug)]
struct Failed(std::io::ErrorKind);

impl From<std::io::Error> for Failed {
    fn from(e: std::io::Error) -> Failed {
        Failed(e.kind())
    }
}

fn connect(d: &Path, most: u128) -> Result<Monitor, Failed> {
    let path = d.join("socket");
    let start = Instant::now();
    let sock = loop {
        match UnixStream::connect(&path) {
            Ok(s) => break s,
            Err(e) if start.elapsed().as_millis() >= most => return Err(e.into()),
            _ => std::thread::sleep(Duration::from_millis(5)),
        }
    };
    sock.set_read_timeout(Some(Duration::from_secs(60)))?;
    Ok(Monitor(BufReader::new(sock)))
}

fn target(kind: &str, name: &str) -> Result<String, String> {
    let valid = |p: &str| {
        p.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
            && p.bytes().all(|x| x.is_ascii_alphanumeric() || b"-_.".contains(&x))
    };
    match kind {
        "repository" if name.split('/').count() == 2 && name.split('/').all(valid) => Ok(format!("/repos/{name}")),
        "organization" if valid(name) && !name.contains(['.', '_']) => Ok(format!("/orgs/{name}")),
        _ => {
            return Err({
                let error = "invalid".to_string();
                error
            });
        }
    }
}

fn after<'a>(args: &'a [String], k: &str) -> Option<&'a String> {
    args.windows(2).find(|a| a[0] == k).map(|a| &a[1])
}

fn kept(name: &str, bytes: &[u8]) -> usize {
    println!("{name} {bytes:?}");
    bytes.len()
}

fn sizes(names: &[&str]) -> Result<Vec<u64>, std::io::Error> {
    let mut out = Vec::new();
    for e in names {
        let metadata = match std::fs::metadata(e) {
            Ok(metadata) => metadata,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                continue;
            }
            Err(e) => {
                return Err(e);
            }
        };
        out.push(metadata.len());
    }
    Ok(out)
}

fn sorted(value: Failed) -> Result<Failed, Failed> {
    match value {
        err if err.0 == std::io::ErrorKind::NotFound => Err(err),
        err => Ok(err),
    }
}

fn main() {
    println!("{:?}", sizes(&["/dev/null", "/dev/none-here"]).unwrap());
    println!("{:?} {:?}", sorted(Failed(std::io::ErrorKind::NotFound)), sorted(Failed(std::io::ErrorKind::Other)));
    let dir = std::env::temp_dir().join(format!("breaks-with-matched-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    println!("{:?}", connect(&dir, 12).err());
    let listener = UnixListener::bind(dir.join("socket")).unwrap();
    let mut sock = connect(&dir, 1000).unwrap();
    let (mut other, _) = listener.accept().unwrap();
    sock.0.get_mut().write_all(b"hello").unwrap();
    drop(sock);
    let mut got = String::new();
    other.read_to_string(&mut got).unwrap();
    println!("{got}");
    std::fs::remove_dir_all(&dir).unwrap();

    for (kind, name) in [("repository", "a/b"), ("repository", "a/b/c"), ("repository", "/b"), ("organization", "ab"), ("organization", "a.b"), ("other", "a")] {
        println!("{:?}", target(kind, name));
    }
    let args: Vec<String> = ["--a", "1", "--b"].iter().map(|s| s.to_string()).collect();
    let arg = |k: &str| args.windows(2).find(|a| a[0] == k).map(|a| a[1].as_str());
    println!("{:?} {}", arg("--a"), arg("--b").unwrap_or("0"));
    println!("{:?} {:?} {:?}", after(&args, "--a"), after(&args, "--b"), after(&args, "1"));
    for boot in [true, false] {
        println!("{}", kept("address", if boot { b"unset" } else { args[0].as_bytes() }));
    }
}
