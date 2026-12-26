use anstyle::{AnsiColor, Color, RgbColor, Style};

fn main() {
    let s = Style::new().bold().underline().fg_color(Some(Color::Ansi(AnsiColor::Red)));
    println!("{}error{}: bad", s.render(), s.render_reset());
    println!("{s}error{s:#}: bad");
    let t = Style::new().bg_color(Some(Color::Rgb(RgbColor(1, 2, 3)))).dimmed();
    println!("{t}x{t:#}{}", AnsiColor::Green.render_fg());
    println!("[{}]", Style::new().render_reset());
}
