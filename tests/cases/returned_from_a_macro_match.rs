// A value matched out of a `Result` and returned from within a macro's repetition.
struct Told(u32);

impl Drop for Told {
    fn drop(&mut self) {
        println!("told {}", self.0);
    }
}

struct Proxy {
    server: String,
    port: u32,
}

impl Proxy {
    fn new(server: String) -> Result<Proxy, Told> {
        if server.is_empty() {
            return Err(Told(1));
        }
        let port = server.len() as u32;
        Ok(Proxy { server, port })
    }

    fn find() -> Option<Proxy> {
        macro_rules! try_env {
            ($($env:literal),+) => {
                $(
                    if let Ok(env) = std::env::var($env) {
                        if let Ok(proxy) = Self::new(env) {
                            return Some(proxy);
                        }
                    }
                )+
            };
        }
        try_env!("NO_SUCH_PROXY_VARIABLE", "PATH");
        None
    }
}

fn main() {
    match Proxy::find() {
        Some(p) => println!("{} {}", p.server.is_empty(), p.port > 0),
        None => println!("none"),
    }
}
