/// Chains of conditions whose `let` lends a part of an `Option` to be changed.
struct App { presenter: Option<u32>, other: Option<u32> }

fn a(app: &mut App) {
    if let Some(p) = app.presenter.as_mut()
        && *p > 0
    {
        *p += 1;
    }
}

fn b(app: &mut App) {
    if let Some(p) = app.presenter.as_mut() {
        if let Some(q) = p.checked_sub(1) {
            *p = q;
        }
    }
}

fn c(app: &mut App) {
    if let Some(p) = app.presenter.as_mut()
        && let Some(q) = p.checked_sub(1)
    {
        *p += q;
    }
}

struct Window {
    w: u32,
}

impl Window {
    fn resize(&mut self, w: u32) -> Result<(), String> {
        self.w = w;
        if w > 5 { Err("big".into()) } else { Ok(()) }
    }
}

fn chained(window: &mut Option<Window>, size: u32) {
    if let Some(presenter) = window.as_mut()
        && let Err(why) = presenter.resize(size)
    {
        println!("resize failed: {why}");
    }
}

fn main() {
    let mut app = App { presenter: Some(5), other: None };
    a(&mut app);
    b(&mut app);
    c(&mut app);
    println!("{:?} {:?}", app.presenter, app.other);
    let mut window = Some(Window { w: 0 });
    chained(&mut window, 3);
    chained(&mut window, 8);
    println!("{}", window.as_ref().unwrap().w);
}
