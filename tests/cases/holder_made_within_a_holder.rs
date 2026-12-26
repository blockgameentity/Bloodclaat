// A struct that holds a `&mut` made as a field of another, whose method is called where it is made; the
// value it holds is handed back to the owner after.
pub struct Page {
    text: String,
    lines: usize,
}

struct Layout<'c, 'w> {
    page: &'w mut Page,
    title: &'c str,
    width: usize,
}

impl<'c, 'w> Layout<'c, 'w> {
    fn new(page: &'w mut Page, title: &'c str, wide: bool) -> Self {
        let width = if wide { title.len() * 2 } else { title.len() };
        Layout { page, title, width }
    }

    fn write(&mut self, body: &str) {
        self.page.text.push_str(self.title);
        self.page.text.push_str(&"-".repeat(self.width));
        self.page.text.push_str(body);
        self.page.lines += 1;
    }
}

struct Auto<'c, 'w> {
    layout: Layout<'c, 'w>,
}

impl<'c, 'w> Auto<'c, 'w> {
    fn new(page: &'w mut Page, title: &'c str, wide: bool) -> Self {
        Self { layout: Layout::new(page, title, wide) }
    }

    fn write_all(&mut self) {
        let body = if self.layout.page.lines > 1 { "again\n" } else { "first\n" };
        self.layout.write(body);
    }
}

fn write(page: &mut Page, title: &str, body: Option<&str>) {
    if title.is_empty() {
        page.text.push('?');
    } else {
        if let Some(body) = body {
            Layout::new(page, title, false).write(body);
        } else {
            Auto::new(page, title, true).write_all();
        }
    }
    page.text.push('.');
}

pub fn run() -> String {
    let mut page = Page { text: String::new(), lines: 0 };
    write(&mut page, "one", None);
    write(&mut page, "two", Some("given\n"));
    write(&mut page, "", None);
    write(&mut page, "three", None);
    let mut auto = Auto::new(&mut page, "kept", false);
    auto.write_all();
    auto.write_all();
    format!("{} {}", page.text, page.lines)
}
