//! Writes items as a derive does: every token gets the one place the macro was called.
use proc_macro::TokenStream;

#[proc_macro]
pub fn items(_: TokenStream) -> TokenStream {
    ITEMS.parse().unwrap()
}

const ITEMS: &str = r#"
pub enum State { Busy { left: u32, log: Vec<String> }, Done(String), Idle }

pub fn step(state: &mut State, by: u32, tag: &str) -> u32 {
    let mut seen = 0;
    match state {
        State::Busy { left, log } if by > 0 => {
            let name = tag.to_string();
            let twice = |n: u32| n * 2;
            let mut push = |s: &str| log.push(s.to_string());
            for i in 0..by {
                if *left == 0 { break; }
                *left -= 1;
                seen += twice(i);
            }
            push(&name);
            let name = format!("{}{}", tag, left);
            push(&name);
        }
        State::Done(text) if tag == "again" => { text.push('!'); }
        s => { *s = State::Idle; }
    }
    seen
}

pub fn walk(rows: &mut Vec<Vec<u32>>, at: usize) -> u32 {
    let mut total = 0;
    if let Some(row) = rows.get_mut(at) {
        row.push(total);
    }
    let first = rows.len();
    for row in rows.iter_mut() {
        let first = row.len();
        if first > 0 { row[0] += 1; }
    }
    let mut i = 0;
    while i < first {
        let row = &mut rows[i];
        row.push(i as u32);
        total += rows[i].len() as u32;
        i += 1;
    }
    total
}

pub fn show(state: &State) -> String {
    match state {
        State::Busy { left, log } => format!("busy {} {:?}", left, log),
        State::Done(text) => format!("done {}", text),
        State::Idle => "idle".to_string(),
    }
}
"#;
