#[derive(Clone)]
struct Lexer {
    at: u32,
}

impl Lexer {
    fn next(&mut self) -> Option<u32> {
        self.at += 1;
        Some(self.at)
    }
}

enum Offset {
    Z,
    Custom { minutes: i32 },
}

fn show(o: &Offset) -> String {
    match *o {
        Offset::Z => "Z".to_string(),
        Offset::Custom { mut minutes } => {
            let mut sign = '+';
            if minutes < 0 {
                minutes *= -1;
                sign = '-';
            }
            format!("{sign}{minutes}")
        }
    }
}

fn through_guard() -> u32 {
    let shared = std::sync::Mutex::new(Lexer { at: 5 });
    {
        let mut held = shared.lock().unwrap();
        held.next();
    }
    let at = shared.lock().unwrap().at;
    at
}

pub fn run() -> String {
    let mut lexer = Lexer { at: 0 };
    let peek = lexer.clone().next().map(|t| t * 10);
    let got = lexer.next();
    format!("{} {peek:?} {got:?} {} {}", through_guard(), show(&Offset::Custom { minutes: -90 }), show(&Offset::Z))
}
