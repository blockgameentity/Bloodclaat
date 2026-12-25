// A parser over a slice iterator kept in a field, whose errors hand out the token met.

#[derive(Debug)]
struct Token(String, u32);

struct Parser<'t> {
    i: core::slice::Iter<'t, Token>,
}

impl<'t> Parser<'t> {
    fn word(&mut self) -> Result<&'t str, (u32, Option<&'t Token>)> {
        match self.i.next() {
            Some(Token(w, 1)) => Ok(w),
            next => Err((7, next)),
        }
    }

    fn pair(&mut self) -> Result<u32, (u32, Option<&'t Token>)> {
        match self.i.next() {
            next @ Some(Token(_, n)) => {
                if *n > 3 {
                    Err((8, next))
                } else {
                    Ok(*n)
                }
            }
            next => Err((9, next)),
        }
    }
}

fn shown(e: (u32, Option<&Token>)) -> String {
    format!("{} {}", e.0, e.1.map_or("end", |t| t.0.as_str()))
}

pub fn run() -> String {
    let tokens = vec![Token("a".into(), 1), Token("b".into(), 2), Token("c".into(), 9)];
    let mut p = Parser { i: tokens.iter() };
    let mut out = Vec::new();
    for _ in 0..2 {
        match p.word() {
            Ok(w) => out.push(w.to_string()),
            Err(e) => out.push(shown(e)),
        }
    }
    for _ in 0..2 {
        match p.pair() {
            Ok(n) => out.push(n.to_string()),
            Err(e) => out.push(shown(e)),
        }
    }
    out.join(",")
}
