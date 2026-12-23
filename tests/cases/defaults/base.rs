//! A trait whose default methods and constant other crates take as they are.

pub trait Named {
    fn name(&self) -> String;
}

/// What a default of `Report` calls: private to this crate.
fn frame(text: &str, width: u32) -> String {
    format!("[{text}:{width}]")
}

pub struct Width(pub u32);

pub trait Report: Named {
    const WIDTH: u32 = 8;

    fn size(&self) -> u32;

    /// Calls its own crate's private function, a supertrait and another method of the trait.
    fn line(&self) -> String {
        // Doubled, so the two methods cannot be confused.
        let twice = |n: u32| n * 2;
        frame(&self.name(), twice(self.size()) + Self::WIDTH)
    }

    fn lines(&self, n: u32) -> String {
        let mut out = String::new();
        for i in 0..n {
            out.push_str(&format!("{i}{}", self.line()));
        }
        out
    }

    fn width(&self) -> Width {
        Width(Self::WIDTH + self.size())
    }
}
