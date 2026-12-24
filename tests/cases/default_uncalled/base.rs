/// A trait with defaults, of which a user calls a few.
pub trait Steps {
    fn step(&mut self) -> Option<u32>;

    /// Called by name on a type.
    fn total(&mut self) -> u32 {
        let mut sum = 0;
        while let Some(x) = self.step() {
            sum += x;
        }
        sum + self.bonus()
    }

    /// Named only by another default.
    fn bonus(&self) -> u32 {
        100
    }

    /// Called only through a bound.
    fn first(&mut self) -> u32 {
        self.step().unwrap_or(0)
    }

    /// Called only through `dyn`.
    fn second(&mut self) -> u32 {
        self.step();
        self.step().unwrap_or(0)
    }

    /// Nothing calls it: left out, or what it uses would be a gap.
    fn named(&self) -> &'static str {
        std::any::type_name::<Self>()
    }

    /// Nothing calls it either, and `Down` overrides it.
    fn kind(&self) -> &'static str {
        "steps"
    }
}

pub struct Down(pub u32);

impl Steps for Down {
    fn step(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0 + 1)
    }

    fn kind(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
}

pub fn first_of<S: Steps>(mut s: S) -> u32 {
    s.first()
}

pub fn second_of(s: &mut dyn Steps) -> u32 {
    s.second()
}
