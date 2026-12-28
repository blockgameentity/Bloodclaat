// A match that gives away what one arm binds, while an arm that binds nothing still names the whole value: Rust moves only on the
// way it takes. Also with a guard that names it, an `if let` with an `else`, and one where no other arm names it, which is given away.
#[derive(Debug, Clone)]
enum Refused {
    Missing,
    School,
    Forbidden(String),
    Down(Vec<String>),
}

#[derive(Debug)]
enum Answer {
    NotFound(&'static str),
    Unauthorized(String),
    Forbidden(String),
    Later(Vec<String>, usize),
}

impl Refused {
    fn message(&self) -> &'static str {
        match self {
            Refused::Missing => "no token",
            Refused::School => "not here",
            Refused::Forbidden(_) => "no",
            Refused::Down(_) => "later",
        }
    }
    fn code(&self) -> usize {
        self.message().len()
    }
}

impl From<Refused> for Answer {
    fn from(error: Refused) -> Self {
        match error {
            Refused::Missing => Answer::Unauthorized(format!("{}!", error.message())),
            Refused::Forbidden(detail) => Answer::Forbidden(detail),
            Refused::School => Answer::NotFound(error.message()),
            Refused::Down(hosts) => Answer::Later(hosts, 1),
        }
    }
}

fn guarded(error: Refused, least: usize) -> Result<String, Refused> {
    match error {
        Refused::Missing if error.code() > least => Ok("long".to_owned()),
        Refused::Forbidden(detail) => Ok(detail),
        _ => Err(error),
    }
}

fn opened(error: Refused) -> String {
    if let Refused::Forbidden(detail) = error { detail } else { error.message().to_owned() }
}

fn given(error: Refused) -> Vec<String> {
    match error {
        Refused::Down(mut hosts) => {
            hosts.push("last".to_owned());
            hosts
        }
        Refused::Forbidden(detail) => vec![detail],
        Refused::Missing | Refused::School => Vec::new(),
    }
}

fn main() {
    let all = [Refused::Missing, Refused::School, Refused::Forbidden("staff only".to_owned()), Refused::Down(vec!["a".to_owned(), "b".to_owned()])];
    for e in &all {
        println!("{:?} | {:?} {:?} | {} | {:?}", Answer::from(e.clone()), guarded(e.clone(), 3), guarded(e.clone(), 30), opened(e.clone()), given(e.clone()));
    }
}
