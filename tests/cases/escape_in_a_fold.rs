//! Text with an escape character, which the translator also marks its own text with, written in a `fold`, as
//! nu-ansi-term's gradients are.
#[derive(Clone, Copy)]
pub struct Shade {
    from: u32,
    to: u32,
}

impl Shade {
    fn at(&self, t: f32) -> u32 {
        self.from + ((self.to - self.from) as f32 * t) as u32
    }

    pub fn build(&self, text: &str) -> String {
        let delta = 1.0 / text.len() as f32;
        let mut result = text.char_indices().fold(String::new(), |mut acc, (i, c)| {
            let temp = format!("\x1B[{}m{}", self.at(i as f32 * delta), c);
            acc.push_str(&temp);
            acc
        });
        result.push_str("\x1B[0m");
        result
    }
}

fn main() {
    println!("{:?}", Shade { from: 10, to: 20 }.build("abcd"));
}
